#[derive(Debug, PartialEq)]
pub enum Command { Home, Back, Up, Down, Left, Right, Select, Click, VolumeUp, VolumeDown, Mute, Screen, Pointer(i16,i16), Digit(u8) }
pub fn parse(input: &str) -> Option<Command> {
 if input.len()>64 {return None;}
 use Command::*;
 match input {
 "home"=>Some(Home),"back"=>Some(Back),"up"=>Some(Up),"down"=>Some(Down),"left"=>Some(Left),"right"=>Some(Right),"select"=>Some(Select),"click"=>Some(Click),"volume_up"=>Some(VolumeUp),"volume_down"=>Some(VolumeDown),"mute"=>Some(Mute),"screen"=>Some(Screen),
 _=>{let mut p=input.split_whitespace();match p.next()? {
 "pointer"=>{let x:i16=p.next()?.parse().ok()?;let y:i16=p.next()?.parse().ok()?;if p.next().is_some()||!(-100..=100).contains(&x)||!(-100..=100).contains(&y){None}else{Some(Pointer(x,y))}},
 "digit"=>{let n:u8=p.next()?.parse().ok()?;if n<=9&&p.next().is_none(){Some(Digit(n))}else{None}},
 _=>None
 }}
 }
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test] fn buttons(){assert_eq!(parse("home"),Some(Command::Home));assert_eq!(parse("digit 9"),Some(Command::Digit(9)));}
 #[test] fn pointer(){assert_eq!(parse("pointer -20 40"),Some(Command::Pointer(-20,40)));assert_eq!(parse("pointer 101 0"),None);}
 #[test] fn rejects(){for s in ["digit 10","pointer 1 2 3","shutdown","pointer x 2",""]{assert_eq!(parse(s),None);}}
}
