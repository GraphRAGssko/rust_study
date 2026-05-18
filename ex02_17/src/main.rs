use std::mem::size_of_val;
use std::ops::RangeTo;

// 개방 범위
// 시작.. 끝
// 시작 생략 =>  0
// 끝 생략 => len()
fn main(){
    let arr = [11,22,33,44,55,66];
    let n = 2;
    let s1 = &arr[..n];
    let s2 = &arr[n..];

    println!("{:?} {:?}", s1, s2);

    let rs1 = 3..;
    // println!("{:?}", &arr[rs1]);

    let rs2 = ..4;
    // println!("{:?}", &arr[rs2]);

    println!("{}", size_of_val(&rs1));
    println!("{}", size_of_val(&rs2));


    let mut sum = 0;
    for i in 10..{  // 10~무한대
        sum += i;
        if sum > 1000 {break;}
        println!("{} {}", i, sum);
    }

    let a = [11,22,33,44];
    let a2 = &a[..];
    println!("{:?}", a2);

    let a = [11,22,33,44];

    // 포함 범위
    let a2 = &a[1..=2];
    println!("{:?}", a2);

    for i in 1..=9{
        println!("{}", i);
    }

    for i in (1..=10).step_by(5){
        println!("{}", i);
    }

}


// 가변 슬라이스
// fn main(){
//     let mut arr = [11,22,33,44];
//
//     let mut sarr_ref = &mut arr[1..3];  // [22,33]
//     println!("5:{:?}", sarr_ref);
//
//     sarr_ref = &mut arr[0..2];
//     sarr_ref[0] = 0;
//
//     println!("{:?}", arr);
// }

// 슬라이스 => Range
// fn main(){
//     //               0  1  2  3  4  5
//     let a = [88,22,33,44,55,66];
//     println!("{}", min(&a));
//     println!("{}", min(&a[2..5]));
//
//     let arr = [23,17,29,16,11,2];
//     let range = 2..6;
//     let slice_ref = &arr[range];
//     println!("11:{}", min(slice_ref));
//
//     let arr = vec![23,17,29,16,11,2];
//     let range = 4..4;
//     let slice_ref = &arr[range];
//     println!("11:{}", min(slice_ref));
//
// }
// fn min(arr:&[i32])->i32{
//     if arr.len() == 0 {
//         return 0;
//     }
//     let mut ret = arr[0];
//     // 0 1 2 3 4
//     for i in 1.. arr.len(){
//         if arr[i]<ret {
//             ret = arr[i];
//         }
//     }
//     ret
// }

// 슬라이스 동기화
// fn main(){
//     let a = [78,38,83,19, 59, 99, 57, 9];
//     println!("{}", min(&a,4, 4 ));
//     // 복사 => ref
//     // 갯수 => ok
//     // 부분이 안된다.
//     // 벡터(x)
//     let a = vec![78,38,83,19, 59, 99, 57, 9];
//     println!("{}", min(&a,4, 4 ));
//
// }
//
// fn min(arr:&[i32], start:usize, count:usize)->i32{
//     let mut ret = arr[start];
//     // 0 1 2 3 4
//     for i in start + 1.. start + count{
//         if arr[i]<ret {
//             ret = arr[i];
//         }
//     }
//     ret
// }


// use std::mem::size_of_val;
// use std::ops::Range;
//
// fn main() {
//     let r: Range<i32> = 0..10;
//
//     // for i in r{
//     //     println!("{}", i);
//     // }
//
//     println!("{:?}  {}  {}  {}", r, r.start, r.end, r.len());
//
//
//     let r1 = 3u8..9u8; // 0000 0011   0000 1001
//     println!("{:?}", r1);
//     let r2 = 2u8..11;  // 1 1
//     println!("{:?}", r2);
//
//     let r3 = 2..11; //4 4
//     println!("{:?}", r3);
//
//     let r4 = -2..11; // 4 4
//     println!("{:?}", r4);
//
//     let r5 = 2..11 as i64; //8 8
//     println!("{:?}", r5);
//
//     println!("{} {} {} {} {}",
//              size_of_val(&r1),
//              size_of_val(&r2),
//              size_of_val(&r3),
//              size_of_val(&r4),
//              size_of_val(&r5)
//     );
//
//     // let r6 = 3u8..12i8; // 타입 일치
//     // println!("{:?}", r6);
//     // let r6:Range<u8> = 3u8..712u8; // 데이터 overflow
//     // println!("{:?}", r6);
//
//     let r7 = false..true;
//     let r7 = 10..0;
//
//     let r7 = 3.6..7.9;
//     let r7 = '가'..'힣';
//
//     let mut cnt = 0;
//     for c in r7{
//         cnt += 1;
//         println!("{:?}",c);
//     }
//
//     println!("53:{}", cnt);
// }
