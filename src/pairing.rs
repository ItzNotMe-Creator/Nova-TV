use std::{io::{self, Read, Write}, net::{TcpListener,TcpStream}, sync::{Arc,atomic::{AtomicBool,Ordering},mpsc::{self,Receiver,SyncSender}},thread,time::{Duration,Instant}};
use hmac::{Hmac,Mac};
use sha2::Sha256;
use crate::remote::{self,Command};
type Signature=Hmac<Sha256>;
pub struct Pairing {pub host:String,pub key:String,pub rx:Receiver<Command>,stop:Arc<AtomicBool>}
impl Drop for Pairing {fn drop(&mut self){self.stop.store(true,Ordering::Relaxed);}}
fn random()->io::Result<[u8;32]>{let mut b=[0;32];getrandom::getrandom(&mut b).map_err(|_|io::Error::other("OS random source unavailable"))?;Ok(b)}
fn line(s:&mut TcpStream,max:usize,stop:&AtomicBool)->io::Result<String>{
 let started=Instant::now();let mut b=Vec::new();
 while b.len()<max && started.elapsed()<Duration::from_secs(30) && !stop.load(Ordering::Relaxed){
 let mut c=[0];match s.read(&mut c){Ok(0)=>break,Ok(_)=>{if c[0]==10{return String::from_utf8(b).map_err(|_|io::Error::other("invalid UTF8"));} b.push(c[0]);},Err(e) if matches!(e.kind(),io::ErrorKind::TimedOut|io::ErrorKind::WouldBlock)=>continue,Err(e)=>return Err(e)}
 }Err(io::Error::other("line limit or timeout"))
}
fn verify(key:&[u8],nonce:&str,seq:u64,cmd:&str,tag:&str)->bool{
 let Ok(bytes)=hex::decode(tag) else{return false;};
 let Ok(mut mac)=Signature::new_from_slice(key) else{return false;};
 mac.update(format!("{nonce}:{seq}:{cmd}").as_bytes());mac.verify_slice(&bytes).is_ok()
}
fn session(mut stream:TcpStream,key:&[u8;32],stop:&AtomicBool,tx:&SyncSender<Command>)->io::Result<()>{
 stream.set_nodelay(true)?;
 stream.set_read_timeout(Some(Duration::from_millis(250)))?;stream.set_write_timeout(Some(Duration::from_secs(2)))?;
 let nonce=hex::encode(random()?);writeln!(stream,"NOVA1 {nonce}")?;
 let mut seq=0u64;let mut window=Instant::now();let mut count=0;
 loop {
 let msg=line(&mut stream,256,stop)?;
 let Some((tag,cmd))=msg.split_once(' ') else{break;};
 if !verify(key,&nonce,seq,cmd,tag){break;}
 seq=seq.checked_add(1).ok_or_else(||io::Error::other("sequence exhausted"))?;
 if window.elapsed()>=Duration::from_secs(1){window=Instant::now();count=0;}
 count+=1;if count>120{break;}
 if cmd=="ping"{
 let mut mac=Signature::new_from_slice(key).map_err(|_|io::Error::other("key"))?;
 mac.update(format!("{nonce}:{}:ack",seq-1).as_bytes());writeln!(stream,"ACK {} {}",seq-1,hex::encode(mac.finalize().into_bytes()))?;continue;
 }
 if let Some(command)=remote::parse(cmd){if tx.try_send(command).is_err(){break;}}
 }
 Ok(())
}
pub fn start()->io::Result<Pairing>{
 let key=random()?;
 // Connecting an unbound UDP socket selects a local route; no datagram is transmitted.
 let probe=std::net::UdpSocket::bind("0.0.0.0:0")?;
 probe.connect("192.0.2.1:9")?;
 let ip=match probe.local_addr()?.ip(){std::net::IpAddr::V4(ip) if ip.is_private()||ip.is_link_local()=>ip,_=>return Err(io::Error::other("No private IPv4 interface detected"))};
 let listener=TcpListener::bind((ip,47821))?;listener.set_nonblocking(true)?;
 let (tx,rx)=mpsc::sync_channel(64);let stop=Arc::new(AtomicBool::new(false));let flag=stop.clone();
 thread::spawn(move||{while !flag.load(Ordering::Relaxed){match listener.accept(){Ok((stream,_))=>{let _=session(stream,&key,&flag,&tx);},Err(e) if e.kind()==io::ErrorKind::WouldBlock=>thread::sleep(Duration::from_millis(50)),Err(_)=>break;}}});
 Ok(Pairing{host:ip.to_string(),key:hex::encode(key),rx,stop})
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn authenticated_loopback(){
  use std::io::{BufRead,BufReader};
  let key=[9;32];let listener=TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();
  let (tx,rx)=mpsc::sync_channel(4);
  let worker=thread::spawn(move||{let (stream,_)=listener.accept().unwrap();let _=session(stream,&key,&AtomicBool::new(false),&tx);});
  let mut client=TcpStream::connect(address).unwrap();client.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
  let mut reader=BufReader::new(client.try_clone().unwrap());let mut hello=String::new();reader.read_line(&mut hello).unwrap();
  let nonce=hello.trim().strip_prefix("NOVA1 ").unwrap();
  let sign=|seq:u64,cmd:&str|{let mut mac=Signature::new_from_slice(&key).unwrap();mac.update(format!("{nonce}:{seq}:{cmd}").as_bytes());hex::encode(mac.finalize().into_bytes())};
  writeln!(client,"{} ping",sign(0,"ping")).unwrap();let mut ack=String::new();reader.read_line(&mut ack).unwrap();assert_eq!(ack.trim(),format!("ACK 0 {}",sign(0,"ack")));
  let tag=sign(1,"home");writeln!(client,"{tag} home").unwrap();assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(),Command::Home);
  writeln!(client,"{tag} home").unwrap();assert!(rx.recv_timeout(Duration::from_secs(3)).is_err());
  drop(client);drop(reader);worker.join().unwrap();
 }
 #[test]fn mac_replay(){let k=[5;32];let mut mac=Signature::new_from_slice(&k).unwrap();mac.update(b"abc:0:home");let tag=hex::encode(mac.finalize().into_bytes());assert!(verify(&k,"abc",0,"home",&tag));assert!(!verify(&k,"abc",1,"home",&tag));assert!(!verify(&k,"new",0,"home",&tag));assert!(!verify(&k,"abc",0,"screen",&tag));}
}
