// micro base|new CIPHER enc|dec SIZE COUNT: the cipher is looked up once, as a Cipheriv does.
mod new { pub(super) use aes::{Aes128,Aes192,Aes256}; #[allow(dead_code)] mod cipher_modes; use cipher_modes::*;
 pub fn run(n:&str,enc:bool,chain:&mut [u8],d:&mut [u8],c:usize){ let k=cipher_by_name(n).unwrap(); let key=[1;32]; for _ in 0..c { block_crypt(std::hint::black_box(k),&key[..k.key_len],chain,enc,d).unwrap(); } } }
mod base { pub(super) use aes::{Aes128,Aes192,Aes256}; #[allow(dead_code)] mod cipher_modes; use cipher_modes::*;
 pub fn run(n:&str,enc:bool,chain:&mut [u8],d:&mut [u8],c:usize){ let k=CipherKind::parse(n).unwrap(); let key=[1;32]; for _ in 0..c { block_crypt(std::hint::black_box(k),&key[..k.key_len()],chain,enc,d).unwrap(); } } }
fn main(){ let a:Vec<String>=std::env::args().collect(); let (sz,c):(usize,usize)=(a[4].parse().unwrap(),a[5].parse().unwrap()); let mut d=vec![3u8;sz]; let mut iv=[2u8;16]; let l=if a[2].contains("ecb"){0}else{16};
 (if a[1]=="new"{new::run}else{base::run})(&a[2],a[3]=="enc",&mut iv[..l],&mut d,c); println!("{:x?} {:x?}",&d[..8.min(sz)],&iv); }
