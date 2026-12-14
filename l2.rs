type P=[i32;120];
fn c(i:i32)->i32{if i as u8%112<8{(0x10030002>>i%112*4&15)<<i/56+4}else{0}}
fn w(s:&P,j:i32,f:i32,t:i32)->bool{j==f||j&136<1&&s[j as usize]<1&&w(s,j+t,f,t)}
fn h(s:&P)->bool{let z=||s.iter().zip(0..);z().any(|(&x,q)|x==2+s[9]&&z().any(|(p,j)|(p+s[9]-9)>>3==0&&g(s,j,q,1)))}
fn g(s:&P,i:i32,f:i32,m:i32)->bool{let b=|q:i32|s[q as usize];let(k,d,v)=(b(i)&7,f-i,20-b(i)*4);let t=d.signum()*(15..18).find(|x|d%x==0).unwrap_or(1);match k{1=>(d-v).abs()==1&&(m>0||b(f)>0||f==b(8))||m<1&&(d==v||d==2*v&&i%96<24)&&w(s,i+v,f+v,v),4=>d*d%765%128==68,2=>d==t||m<1&&d*d==4&&{let r=f+(d*3>>2);c(r)&!b(10)>0&&!h(s)&&l(s,i,i+t)&&w(s,i+t,r,t)},_=>(k+k*4%t)&1>0&&w(s,i+t,f,t)}}
fn u(s:&mut P,i:i32,f:i32,p:i32)->bool{let(d,m,e)=(f-i,i+f>>1,f==s[8]);let(i,f)=(i as usize,f as usize);let k=s[i]&7;let q=s[f]<1&&k!=1;if k==1&&e{s[f^16]=0}s[f]=if k==1&&f%112<8{p|s[9]}else{s[i]};s[i]=0;if k==2&&d*d==4{s.swap(m as usize,(m+(d*5>>2))as usize)}s[8]=if k==1&&d*d>999{m}else{8};q}
fn l(s:&P,i:i32,f:i32)->bool{(i|f)&!119==0&&(s[i as usize]-s[9]-1)>>3==0&&(s[f as usize]-s[9]-1)>>3!=0&&g(s,i,f,0)&&{let mut n=*s;u(&mut n,i,f,3);!h(&n)}}
fn main(){let mut s=[0;120];for x in 0..8{s[x]=0x54623645>>x*4&15;s[x+16]=1;s[x+96]=9;s[x+112]=s[x]+8}s[8]=8;let(mut v,mut n,mut z,mut r,mut L)=(vec![s],0,"",1,std::io::stdin().lines());while{print!("[2J[H

   {}   M={n}   R={r}

   ",if z==""&&h(&s){"C!"}else{z});for w in 0..64{let d=w+(w&56)^7<<4-s[9]/2;print!("{} ",b"-PKQNRB..pkqnrb"[s[d]as usize]as char);if w%8>6{print!("{}
   ",d/16+1)}}print!("{}

",if s[9]>0{"h g f e d c b a"}else{"a b c d e f g h"});z==""}{let Some(Ok(k))=L.next()else{break};let k=(k.to_lowercase()+"qqqq").into_bytes();let q=|j:usize|k[j]as i32+k[j+1]as i32*16-881;let(i,f)=(q(0),q(2));if l(&s,i,f){s[10]|=c(i)|c(f);n=(n+1)*u(&mut s,i,f,match k[4]{114=>5,98=>6,110=>4,_=>3})as i32;s[9]^=8;if!(0..120).any(|j|s[j as usize]==1+s[9]&&l(&s,j,s[8])){s[8]=8}v.push(s);r=v.iter().filter(|x|**x==s).count();z=if!(0..120).any(|i|(0..120).any(|f|l(&s,i,f))){if!h(&s){"SM"}else if s[9]>0{"W#"}else{"B#"}}else{let mut o=0;for(p,i)in s.iter().zip(0..){let k=p&7;if k>5{o|=i%15%2+1}else{o+=k%2*5+k/3*4}}if o<5&&o!=3{"DP"}else if r>4{"5R"}else if n>149{"75"}else{""}}}}}