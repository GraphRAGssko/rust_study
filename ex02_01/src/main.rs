// 참조 가변성
fn main() {
    let mut a = 10;   // 100
    let mut b = 20;       // 104
    let mut p = &mut a;     // 104
    println!("6:{}  {}", *p, p);
    *p += 2;
    println!("8:{}  {}", *p, p);

    p = &mut b;
    *p += 5;
    println!("12:{}  {}", *p, p);

}


// 참조
// fn main(){
//     let a = 15;
//     let b = &a;
//     let c = &b;
//     //    a           b       c
//     //    15(d)      100(r)     200(r)
//     //    100         200
//     //
//
//     println!("11:{}  {}  {}", a, *b, b);
//     println!("12:{}  {}   {}", a, *b, **c);
//     println!("13:{}  {}   {}", a, b, c);
//     // println!("14:{}  {}   {}", a, b, *****c);// x
//
//     let d = &&&&7;
//     println!("{} {} {} {} {}", ****d, ***d, **d, *d, d);
//
// }

// 인자를 참조로 전달 하는 방법
// fn main(){
//     let mut arr = [10,20,30,40,50];
//
//     double(&mut arr);   // arr의 메모리 번지 ,  바뀔수 있는 변수 arr의 주소(참조)
//     println!("{:?}", arr);
// }
//
// //    a
// //    20   40   60    80   100
// //    100  104  108  112   116
// // &arr => 100
// // a 100 => a = 100 =>  *a => 10
// fn double(a:&mut [i32;5])->(){
//     for n in 0..5{
//         a[n] *= 2; // a == *a
//     }
// }

// 호출자의 변수 변경
// fn main(){
//     let mut arr = [10,20,30,40, 50];
//
//     arr = double(arr);
//
//     println!("7:{:?}", arr);
// }
//
// fn double (mut a:[i32;5])->[i32;5]{
//     for n in 0..a.len(){
//         a[n] *= 2;
//     }
//     a
// }
// // arr : ========================
//

// // 여러 형태의 반환값
//
// fn main(){
//     let r1 = f1();
//     let r2 = f2();
//     let r3 = f3();
//     let r4 = f4();
//     let r5 = f5();
//     println!("{}", r2.a);
//     println!("{}", r3.0);
//     println!("{}", r4[2]);
//     println!("{}", r5[0]);
//
// }
//
// enum E{E1, E2}
// struct S{a:i32, b:bool}
// struct TS(f64, char);
//
//
// fn f1()->E{E::E1}
// fn f2()->S{S{a:49, b:true}}
// fn f3()->TS{TS(4.1, 'W')}
// fn f4()->[i64;4]{[7,2,-4,10]}
// fn f5()->Vec<i64>{vec![12000]}
//


// 여러개의 값 반환
//
// fn main(){
//     let ret = calc(10.,2.);
//     println!("{}  {}  {}  {} ", ret.0, ret.1, ret.2, ret.3);
// }
//
//
//
// fn calc(x:f64, y:f64)->(f64, f64, f64, f64){
//     (x+y, x-y, x*y, x/y)
// }


// 조기 리턴
// fn main(){
//     println!("{}", f(10.0));
//     println!("{}", f(-10.0));
//     f1(0);
//     f1(4);
//     f1(7);
//     f1(8);
//
//     let x = f2();
// }
//
// // 실수를 받아 들여
// // 0보다 작거나 같으면 이면 0을 반환
// // 양수이면, + 3을 반환
// fn f(x:f64)->f64{
//     if x <= 0.0 {return 0.;}
//     x + 3.0
//     // // return x + 3.0;
//     // //
//     // x+3.0
// }
//
// fn f1(x : i32){
//     if x<=0 {return;}
//     if x== 4{return();}
//     if x== 7{return{};}
//     println!("{}", x);
// }
//
// fn f2()->i32{3}
//


// 값을 반환 받기
// fn 함수명(인수1:타입1, 인수2:타입2..)->반환형{
//      return 데이터;
// }

// 리턴값이 없으면   fn 함수명()->(){} , fn 함수명(){}
// fn main(){
//     let mut x = 10.0;
//     x = double(x);
//     println!("{}", x);
// }
//
// fn double(mut a:f64)->f64{
//     a = a * 2.0;
//     // return a;   // 문장
//     a // 표현식
// }
//
// fn f1()->i32{4.5;"abc";73}
// fn f2()->i32{4.5;"abc";73i32}
// fn f3()->i32{4.5;"abc";73+100}
// // fn f4()->i32{4.5;"abc";false}
// // fn f5()->i32{4.5;"abc";()}
// fn f6()->i32{4.5;"abc";return 73;}


// // 값에 의한 인수의 전달
// fn main(){
//     let mut a = 10;
//     a = 20;
//     println!("5:{}", a);
//     print_double(a);
//     println!("7:{}", a);
//     // main->a : 20
// }
//
// fn print_double(mut a:i32){
//     a = a * 2;
//     println!("13:{}",a);
// }

// 함수 인수 전달
// fn 함수명(인수1:타입1, 인수2:타입2){}
// 함수명(데이터1, 데이터2);
//
// fn main(){
//     print_sum(10.1, 20.3);
//     print_sum(3.0, 5.0);
//
//     // f(3.0);
//     // f(3u16);
//     f(3);
//     f(3_i16);
// }
//
// fn f(a:i16){}
//
//
// fn print_sum(a:f64, b:f64){
//     println!("{} + {} = {}", a, b, a+b);
// }

// 함수 중복 정의
// fn main() {
//     let a = 10;
//     println!("{}", a);
//
//     let a = 'A';
//     println!("{}", a);
//
//     {
//         f1();
//         fn f1() {
//             println!("111111");
//         }
//     }
//     f1();
//     fn f1() {
//         println!("222222");
//     }
// }

// 중보코드를 1회 작성
// 유지 보수
// 모듈화

// 함수 정의
//  fn 함수명(){
//      코드1;
//      코드2;
//      코드3;
// }

//   함수명(); => 호출


// fn main() {
//
//     // println!("{}",a);
//     // let a = 2;
//
//     f1();
//     fn f2(){
//         println!("2222222");
//
//         fn f22(){
//
//         }
//     }
//
//     f2(); f1(); f2();
// }
//
// fn f1(){
//     println!("11111");
// }
