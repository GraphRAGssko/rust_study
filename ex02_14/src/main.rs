use std::fmt::format;

// 문자열 연결
fn main(){
    let s1 = "s1";
    let s2 = "s2";
    let d1 = "d1".to_string();
    let d2 = "d2".to_string();

    // 정적문자열 + 정적문자열
    let ret = format!("{}{}",s1,s2);
    println!("{}",ret);
    // 정적문자열 + 동적문자열
    let ret = format!("{}{}",s1,d1);
    println!("{}",ret);
    // 동적문자열 + 정적문자열
    let ret = format!("{}{}",d1,s2);
    println!("{}",ret);
    // 동적문자열 + 동적문자열
    let ret = format!("{}{}",d1,d2);
    println!("{}",ret);

    let arr_str = ["가","나","다"];
    let mut ret = String::new();

    for s in arr_str{
        // println!("{}",s);
        // ret = format!("{}{}", ret, s);
        // ret.push_str(s);
        ret += s;
    }
    println!("30:{}", ret);


    let ch = '!';
    ret.push(ch);
    println!("37:{}", ret);
    let s9 = "라마바".to_string();
    ret.push_str(&s9);
    println!("40:{}", ret);
}
// 동적문자열 -> 정적문자열
// &str <- &String
// fn main(){
//     let s1 = "abc".to_string();
//     let s2 = &s1;
//     let s3:&str = &s1;
//
//     println!("{} {} {}", s1, s2,s3);
//     // 정적문자열변수  = &동적문자열변수
//     // &str <- &String
// }

// 동적 문자열 생성
// fn main(){
//     let s1 = String::new();
//     let s2 = String::from("");
//     let s3 = "".to_string();
//     let s4 = format!("");
//
//     println!("8:{}, {}, {}, {}",s1,s2,s3,s4);
//
//     let s5 = "가나다";
//     let s6 = String::from(s5);
//     let s7 = s5.to_string();
//     // let s8 = format!(s5);
//     // let s8 = format!("{s5}");
//     let s8 = format!("{}",s5);
//     println!("{} {} {}", s6, s7, s8);
// }

// use std::mem::size_of_val;
//
// // 동적 문자열의 구현
// fn main(){
//     let mut s1:String = "".to_string();
//     s1.push('a');
//
//     let mut s2:String = "".to_string();
//     s2.push('가');
//
//     let mut s3:String = "".to_string();
//     s3.push('😍');
//
//     // &str => 번지, 길이
//     //              64, usize, usize => 24
//     // String => 처음시작번지, 길이, 버퍼(용량)
//     //                  .len()     .capacity()
//
//     println!("17:{} {}", s1.len(), s1.capacity());
//     println!("18:{} {}", s2.len(), s2.capacity());
//     println!("19:{} {}", s3.len(), s3.capacity());
//
//     println!("-------------");
//     let mut s4 = "".to_string();
//     for c in 0..16{
//         s4.push('a');
//         println!("24:{:p} {} {}", s4.as_ptr(), s4.len(), s4.capacity());
//     }
//     let s5 = "b".to_string();
//
//     s4.push('a');
//     for c in 0..60{
//         s4.push('a');
//         println!("32:{:p} {} {}", s4.as_ptr(), s4.len(), s4.capacity());
//     }
//
//     println!("{}", size_of_val(&s4));
// }

// 동적 문자열
// fn main(){
//     let mut a : String = "가".to_string();
//     a.push('나');
//     a.push('다');
//     a.push('라');
//     println!("{}", a);
//
//     let mut s = "abc".to_string();
//     println!("10:{}", s);
//     s.remove(0);
//     println!("12:{}", s);
//     s.insert(1,'d');
//     println!("14:{}", s);
//     s.push('e');
//     println!("16:{}", s);
//     s.pop();
//     println!("18:{}", s);
//
//
//     let mut k : String = "가나다".to_string();
//     println!("22:{}", k);
//
//     k.remove(1);
//     //  가  나  다
//     //  ??? ??? ???
//     println!("24:{}", k);
//
//     //    나    다
//     //    ??????
//     //    ?!!!?????
//     // k.insert(1,'라');
//     // println!("28:{}", k);
//
//     let insert_index = k.char_indices()
//         .nth(1) // 삽입하려는 문자 위치
//         .map(|(idx, _)| idx)
//         .unwrap_or_else(|| s.len()); // 인덱스를 찾거나, 찾지 못하면 문자열의 끝을 반환
//
//     k.insert(insert_index,'라');
//     println!("38:{}", k);
//
//     k.push('마');
//     println!("42:{}", k);
//     k.pop();
//     println!("44:{}", k);
//
// }

//정적 문자열
//  => 고정 길이 문자열
//  => &str
// use std::mem::size_of_val;
// fn main() {
//     let a : &str = "";
//     let b : &str = "123456";
//     let c : &str = "abcd가";
//     let k = 10.0;
//
//     println!("{}", size_of_val(a)); // => 바이트수 0
//     println!("{}", size_of_val(b)); // 10
//     println!("{}", size_of_val(c)); // 7 바이트
//
//     println!("{}", size_of_val(&a));    // 8(어드레스 크기) + 8(문자열 바이트수)
//     println!("{}", size_of_val(&b));
//     println!("{}", size_of_val(&c));
//
//     println!("{}", size_of_val(&&a));   // 8
//     println!("{}", size_of_val(&&b));
//     println!("{}", size_of_val(&&c));
//
// }
//
