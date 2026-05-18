// Result<T,E> 제네릭 열거형

fn divide(n1:f64, n2:f64)->Result<f64, String>{
    if n2 == 0.0{
        Err("0으로 나눌수 없습니다.".to_string())
    } else {
        Ok(n1/n2)
    }
}

fn show_divide(num1:f64, num2:f64 ){
    match divide(num1, num2){
        Ok(r) => println!("결과:{}", r),
        Err(str) => println!("에러 : {}", str)
    }
}

fn main(){
    show_divide(2.0, 0.0);
    show_divide(6.0, 2.0);
}



// // Option<T> 제네릭처리
// // null 처리 가 가능하도록 데이터를 처리
// fn main(){
//     let mut v = vec![10,20,30];
//
//     for n in 0..5{
//         let item:Option<i32> = v.pop();
//         // Option 결과 값 2종
//         //      Some(데이터)   => 데이타 있음
//         //      None    => Null
//         match item {
//             Some(d)=>println!("데이터 : {}", d),
//             None => println!("데이터 없음.")
//         }
//     }
// }

// // 제네릭 열거형
// enum Result1<T1, T2, T3>{
//     Success(T1),
//     Failure(T2, T3),
//     Uncertainty
// }
//
// fn main(){
//     let ret = Result1::Success(12u32);
//     let ret = Result1::Failure(404i32,"자료가 존재하지 않습니다.");
// }


// // 제네릭 메커니즘
// fn swap<T1, T2>(a:T1, b:T2) -> (T2, T1){
//     return (b, a);
// }
// // swap => i32, f64
// fn swap_i32_f64(a:i32, b:f64)->(f64, i32){
//     return (b, a);
// }
//
// fn swap_i32_i32(a:i32, b:i32)->(i32, i32){
//     return (b, a);
// }
//
// fn swap_f64_bool(a:f64, b:bool)->(bool, f64){
//     return (b, a);
// }
//
//
// fn main() {
//     println!("{:?}", swap_i32_f64(10, 27.4));
//     println!("{:?}", swap_i32_i32(10, 27));
//     println!("{:?}", swap_f64_bool(5f64, true));
// }
//

// // 제네릭 구조체 , 제네릭 튜플-구조체
//
// struct S<T1, T2> {
//     // i32 => T1
//     // f64 => T2
//     c1: char,
//     n1: T1,
//     n2: T1,
//     n3: T2,
// }
//
// struct TS<T1, T2>(
//     char, T1, T1, T2
// );
//
// fn main() {
//     let s1 = S{c1:'A', n1:10, n2:20, n3:98.7 };
//     let s2 = S{c1:'A', n1:10.0, n2:20.0, n3:98 };
//
//     let ts1 = TS('a', 34, 19, 19.7);
//     let ts2 = TS('a', 34.0, 19.0, 29.7);
//
//     println!("{}", s1.n3);
//     println!("{}", s2.n3);
//     println!("{}", ts1.3);
//     println!("{}", ts2.3);
// }


// 파라미터 추론
// fn main(){
//     let a  = f2('a', 7, 13);
//     let b = f2('b', 2.18, 9.9);
//
//     println!("{}",a);
//     println!("{}",b);
// }
//
// fn f2<T>(ch:char, num1:T, num2 : T ) -> T{
//     if ch == 'a' {num1}
//     else {num2}
// }

// // 제네릭 함수
// fn main(){
//     println!("{}", f2::<f64>('a', 3.14, 7.4));
//     println!("{}", f2::<i16>('b', 7, 9));
//     println!("{}", f2::<i32>('a', 7, 9));
//
// }
//
// // i16 => T
// fn f2<T>(ch:char, num1:T, num2 : T ) -> T{
//     if ch == 'a' {num1}
//     else {num2}
// }

// fn main(){
//     // let a:f64 = 3.1;
//     // square_root(a as f32);
//
//     println!("{}", f2('a', 37.1 as i16,41. as i16 ));
//
// }
//
// fn square_root(x:f32)->f32{
//     x
// }
//
// fn f2_i16_i16(ch:char, num1:i16, num2:i16)-> i16{
//     if ch == 'a' {num1}
//     else {num2}
// }
// fn f2_i32_i32(ch:char, num1:i32, num2:i32)-> i32{
//     if ch == 'a' {num1}
//     else {num2}
// }
// fn f2_f64_f64(ch:char, num1:f64, num2:f64)-> f64{
//     if ch == 'a' {num1}
//     else {num2}
// }
