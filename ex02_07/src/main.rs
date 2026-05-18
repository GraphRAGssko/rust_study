// 박싱 언박싱
// 박싱 : 스택 -> 힙
// 언박싱 : 번지 -> 데이터를 힙에서 읽어 오는거
fn main(){
    let a = 7;  // 스택
    let a_box:Box<i32>;
    let mut a_ref : & i32 = &a;

    println!("{}  {}", a, *a_ref);

    a_box = Box::new(a+2);
    a_ref = &*a_box;
    // a_box = &*a_ref;
    println!("{} {} {}", a, *a_ref, *a_box);

}

// // 스택 변수 -> 힙메모리 변수
// // Box 의 동작
// fn f(p:&f64){
//     let a = Box::new(*p);
//     {
//         let b = Box::new([10,20,30]);
//         println!("{} {:?}", *a, *b);
//     }
//     let c = Box::new(true);
//     println!("{}  {}", a, c);
// }
//
// fn main(){
//     f(&3.14);
// }
//
//

// 스택 할당 제한사항
// 힙할당
// Box:new(데이터);
// 100만개의 f64 변수 할당.400백만 놀아. 10바이트
// => 홀수번째 데이터 해지,
// //   a      a        a       a       a
// const SIZE : usize = 100_000;
// const N_ARRAY : usize = 1_000_000;
//
// fn creat_array()->Box<[u8;SIZE]>{
//     Box::new([0u8;SIZE])
//
// }
//
// fn recursive_func(n:usize){
//     let a = creat_array();
//     println!("{}  {} ", N_ARRAY - n + 1, a[0]);
//     if n > 1 {
//         recursive_func(n-1)
//     }
// }
//
// fn main(){
//    recursive_func(N_ARRAY);
// }
//

// // 스택 할당
// // 메모리 할당 위에서 아래로 할당
//
// fn f1(x1:i32){
//     let y1 = 2 + x1;
// }
//
// fn f2(x2:i32){
//     f1(x2 + 7);
// }
//
// fn main(){
//     let k = 30;
//     f1(k + 5);
//     f2(50);
// }







// 정적 할당
// 전역 변수    => 스택
// static A: u32 = 3;
// static B: i32 = 1_000_000;
//
// fn main() {
//     // a = 6;
//     let c = 10;
//
//     println!("{}  {}  {}", A, B , c);
//     sub();
//
//     unsafe { f1(); }
//     unsafe { f1(); }
//     unsafe { f1(); }
//     unsafe { f1(); }
//     unsafe { f1(); }
// }
//
// unsafe fn f1(){
//     static mut cnt : i32 = 0;
//
//     cnt+=1;
//
//     if cnt >= 5 {
//         println!("시험판이 완료되었습니다.더이상 사용할수 없습니다.");
//         return;
//     }
//     println!("사용횟수:{}", cnt);
// }
//
// fn sub() {
//     println!("{}  {}", A, B);
// }

// 선형 주소 지정방식
// 메모리 할당의 종류
// 1. 정적 할당
// 2. 스택 할당
// 3. 힙 할당
// 4. 레지스터 할당   => CPU => C, AS
//  c, c++
//  malloc, new
