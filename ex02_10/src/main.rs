// 벡터 할당
fn main(){
    let mut v = Vec::with_capacity(1_000_000);
    let mut prev_capacity = std::usize::MAX;
    for i in 0..1_000_000{
        let cap = v.capacity();
        if cap != prev_capacity {
            println!("{} {} {}", i, v.len(), cap);
            prev_capacity = cap;
        }
        v.push(i);
    }
    println!("{} {} ", v[999_999], v.capacity());
}

// fn main(){
//     // let mut v = vec![0;0];
//     // println!("{} {}", v.len(), v.capacity());
//     //
//     // v.push(10);
//     // println!("{} {}", v.len(), v.capacity());
//     //
//     // v.push(20);
//     // println!("{} {}", v.len(), v.capacity());
//     //
//     // v.push(30);
//     // println!("{} {}", v.len(), v.capacity());
//     //
//     // v.push(40);
//     // println!("{} {}", v.len(), v.capacity());
//     //
//     // v.push(50);
//     // println!("{} {}", v.len(), v.capacity());
//
//     let mut v = vec![0;0];
//     let mut prev_capacity = std::usize::MAX;
//     for i in 0..1_000_000{
//         let cap = v.capacity();
//         if cap != prev_capacity {
//             println!("{} {} {}", i, v.len(), cap);
//             prev_capacity = cap;
//         }
//         v.push(1);
//     }
// }


// // 복합 데이터 유형
// use std::mem::*;
// fn main(){
//     enum E1{E1a, E1b}
//     enum E2{E2a, E2b(f64)}
//
//     println!("{} {} {} {} {} {}",
//         size_of_val(&[0i16;80]), // 2 * 80 => 160
//         size_of_val(&(0i16, 0i64)), // 2 + 8 => 10   2  ______    8 => 16
//         size_of_val(&[(0i16, 0i64);100]), // 16 * 100 => 1600
//         size_of_val(&E1::E1a), // 1 => 256
//         size_of_val(&E2::E2a), // 1 => 8
//         size_of_val(&vec![(0i16, 0i64);100]), // 1600 => 24 => 8
//     );
//
// }

// 메모리 에서 바이트의 주소
// fn main(){
//     let b1 = true;
//     let b2 = false;
//     let b3 = true;
//     let a1 = 10i32;
//     let b4 = true;
//     let a2 = 11i32;
//     let b5 = true;
//
//     println!("{:p}", &b1);
//     // 0x 00 00 08   c4 0f f4 3d
//     //
//     println!("{:p}", &b2);
//     println!("{:p}", &b3);
//
//     println!("{:p}", &a1);
//
//     println!("{:p}", &b4);
//     println!("{:p}", &a2);
//     println!("{:p}", &b5);
//
// }

// 기본 타입의 표현
//
// fn as_bytes<T>(o:&T)->&[u8]{
//     unsafe{
//         std::slice::from_raw_parts(
//             o as *const _ as *const u8,
//             std::mem::size_of::<T>()
//         )
//     }
// }
//
// fn main() {
//     println!("{:?}", as_bytes(&1i8));
//     println!("{:?}", as_bytes(&2i16));  // 2바이트 정수
//     // 0000 0010  0000 0000
//     println!("{:?}", as_bytes(&3i32));  // 4바이트 정수
//     println!("{:?}", as_bytes(&'A'));  // 4바이트 정수
//     //  0100 0001   0000 0001
//
//     println!("{:?}", as_bytes(&true));  // 4바이트 정수
//     println!("{:?}", as_bytes(&false));  // 4바이트 정수
//
//     println!("{:?}", as_bytes(&(5i32 + 1 * 256 + 6 * 256*256)));  // 8바이트 정수
//     // 0000 0000    0000 0110      0000 0001     0000 1001
//
//     // 123  =>  3    2     1  => 100
//     //          100 101   102
//
// }


// 기본 타입의 크기
// use std::mem::*;
// fn main(){
//     println!("i8 : {} 바이트", size_of::<i8>());
//     println!("i16 : {} 바이트", size_of::<i16>());
//     println!("i32 : {} 바이트", size_of::<i32>());
//     println!("i64 : {} 바이트", size_of::<i64>());
//     println!("i128 : {} 바이트", size_of::<i128>());
//     println!("isize : {} 바이트", size_of::<isize>());
//
//     println!("u8 : {} 바이트", size_of::<u8>());
//     println!("u16 : {} 바이트", size_of::<u16>());
//     println!("u32 : {} 바이트", size_of::<u32>());
//     println!("u64 : {} 바이트", size_of::<u64>());
//     println!("u128 : {} 바이트", size_of::<u128>());
//     println!("usize : {} 바이트", size_of::<usize>());
//
//     println!("f32 : {} 바이트", size_of::<f32>());
//     println!("f64 : {} 바이트", size_of::<f64>());
//
//     println!("char : {} 바이트", size_of::<char>());
//     println!("bool : {} 바이트", size_of::<bool>());
//
//     // 주소(메모리 주소)의 크기 : 8 => 64비트 컴퓨터
//     // 4 => 32비트 컴퓨터
//     println!("bool : {} 바이트", size_of::<&i8>());
//     println!("bool : {} 바이트", size_of::<&u32>());
//
//
// }

// // use 문
// use std::mem::*;
// // use std::mem::size_of_val;
//
// fn main() {
//     let a : i32;    // 4바이트
//
//     println!("{}", size_of::<i32>());
//     println!("{}", size_of::<bool>());
//     println!("{}", size_of_val(&3.14));
// }
//

// // 객체의 크기 파악하기
// fn main() {
//     let a : i32;    // 4바이트
//
//     println!("{}", std::mem::size_of::<i32>());
//     println!("{}", std::mem::size_of::<bool>());
//     println!("{}", std::mem::size_of_val(&3.14));
// }
