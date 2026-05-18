// 클로저 호출 구문
fn main(){
    let factor = 2;
    let multiply = |a| a * factor;

    println!("{:?}", multiply(13));

    let m_ref = &multiply;
    println!("{:?}", (*m_ref)(7));
    println!("{:?}", m_ref(7));
    println!("{:?}", (|a| a * factor)(8));
    println!("{:?}",|a|->i32{a * factor}(11));

    println!("{}", (|v:&Vec<i32>|{
        let mut sum = 0;
        for i in 0..v.len(){
            sum += v[i];
        }
        sum
    })(&vec![11,22,33]));
}

// 클로져
// use std::cmp::Ordering;
//
// fn main() {
//     let mut arr = [7, 1, 4, 9, 10, 3];
//     println!("5:{:?}", arr);
//     // let sub = |a:&i32, b:&i32|->Ordering{
//     //     if b > a { Ordering::Greater}   // Ordering::Greater => 위치를 바꾼다.
//     //     else if b < a {Ordering::Less}
//     //     else {Ordering::Equal}
//     // };
//
//     // 내림차순 정렬 => sort_by
//     // arr.sort_by(
//     //     |a: &i32, b: &i32| -> Ordering{
//     //     if b > a { Ordering::Greater }   // Ordering::Greater => 위치를 바꾼다.
//     //     else if b < a { Ordering::Less } else { Ordering::Equal }
//     // });   // 함수명 == 함수 코드의 시작주소.
//     // arr.sort_by(|a,b|a.cmp(b));
//     arr.sort_by(|a,b|b.cmp(a));
//
//     println!("16:{:?}", arr);
// }
//

// 환경(변수) 캡춰
// fn main(){
//     let b:f64=5.0;
//     let a = 3.14;
//
//     {
//         println!("{}", a);
//     }
//
//
//     // fn print_fn(x:f64) {
//     //     println!("{}", x * b);
//     // }
//
//     let print_fn = |x:f64| {
//         println!("{}", x * b);
//     }; // 클로져 => 익명함수
//
//     print_fn(10.1);
// }

// 일회용 함수
//use std::cmp::Ordering;
// fn main() {
//     let mut arr = [7,1,4,9,10,3];
//     println!("{:?}",arr);
//     // arr.sort();
//     // println!("{:?}",arr);
//
//     // 내림차순 정렬 => sort_by
//     arr.sort_by(sub);   // 함수명 == 함수 코드의 시작주소.
//     println!("{:?}",arr);
// }
//
// fn sub(a:&i32, b:&i32)->Ordering{
//     if b > a { Ordering::Greater}   // Ordering::Greater => 위치를 바꾼다.
//     else if b < a {Ordering::Less}
//     else {Ordering::Equal}
// }
