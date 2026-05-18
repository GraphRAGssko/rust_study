use std::path::Component::ParentDir;

// 이터레이터 어댑터 : enumerate
fn main(){
    let arr = ['가', '나', '다'];
    // for index in 0..arr.len(){
    //     println!("{} : {}", index, arr[index]);
    // }

    // let mut index = 0;
    //
    // for item in arr.into_iter(){
    //     println!("{} : {}", index, item);
    //     index += 1;
    // }

    for (index, item) in arr.into_iter().enumerate(){
        println!("{} : {}", index, item);
    }


}
// // 이터레이터 어댑터 : 맵(map)
// fn main(){
//     let arr = [10,42,-71,81];
//
//     for item in arr.into_iter(){
//         println!("{}", item * 2);
//     }
//
//     println!(" ");
//     for item in arr.into_iter().map(|x|{x*2}){
//         println!("{}", item);
//     }
//
// }

// 이터레이터 어댑터 : 필터(filter)
// fn main(){
//     // 배열에서 음수만 출력
//     let arr = [10,-20,30,40,-50,60];
//
//     // for item in arr.into_iter(){
//     //     if item < 0{
//     //         println!("{}", item);
//     //     }
//     // }
//
//     // println!("{:?}", arr.into_iter().filter(|x|{*x<0}));
//
//     for item in arr.into_iter().filter(|x|{*x>0}){
//         println!("{}", item);
//     }
//
//     let arr = [10,2,3,4,5,6];
//     for item in arr.into_iter().filter(|x|{*x%2 == 1}){
//         println!("{}", item);
//     }
// }



// iterator 생성기
// chars()
// bytes()
// into_iter()
// iter()
// iter_mut()
//for 문 축약 형
// fn main(){
//     for item_ref in &mut vec![10,20,30]{
//         *item_ref +=  1;
//
//         println!("{}", *item_ref);
//     }
// }

// Mutation iterator
// fn main(){
//     // let s1 = &[3,4,5];
//     // let mut iterator = s1.iter();
//     //
//     // for item_ref in iterator{
//     //     println!("{}", *item_ref);
//     // }
//
//     let mut v = vec![30,40,50];
//     let iterator = v.iter_mut();
//     // into_iter()
//     // iter()
//     // iter_mut()
//
//     for item_ref in iterator{
//         *item_ref += 1;
//         println!("{}", *item_ref);
//     }
//
//     println!("{:?}", v);
//
//
//
// }
// // 참조 이터레이터
// fn main(){
//     let v = vec![10,20,30];
//     let v_ref_iter = v.iter();
//
//     for item_ref in v_ref_iter{
//         println!("{}", *item_ref + 1);
//     }
// }


// // 벡터, 배열, Slices
// fn main(){
//     let v = vec![10,20,30];
//     let a = [40,50,60];
//
//
//     for item in v.into_iter(){
//         println!("{}", item);
//     }
//
//     for item in a.into_iter(){
//         println!("{}", item);
//     }
//
//     // let v_iter = v.into_iter();
//     // println!("{:?}", v_iter);
//     //
//     // for mut item in v_iter{
//     //     item += 1;
//     //     println!("9 : {}", item);
//     // }
// }

// iterator : 시작이 있어야 한다.
// (0u32..10).next()  => O
// (0u32..).next()  => O
// (..10u32).next()  => X
// (..).next()  => X

// fn main(){
//     print_codes("ab가😍");
//     print_codes_for("ab가😍");
//     print_bytes("ab가😍");
// }
// fn print_bytes(s:&str){
//     for b in s.bytes(){
//         println!("{}", b);
//     }
// }
//
// fn print_codes_for(s:&str){
//     for c in s.chars(){
//         println!("{} : {}", c, c as u32);
//     }
// }
// fn print_codes(s:&str){
//     let mut iter = s.chars();
//
//     loop{
//         match iter.next(){
//             Some(c)=>{println!("{} : {}", c, c as u32)}
//             _ => break
//         }
//     }
// }

// 문자열 스케닝
// use std::str::Chars;
// fn main(){
//     print_n("가나다", 1); // 나  인쇄
//     print_n("ab❤️cde", 3); // d  인쇄
// }
//
// fn print_n(s:&str, mut n:u32){
//     let mut iter:Chars =  s.chars();
//
//     loop{
//         let item = iter.next();// Next Cursor
//         match item {
//             Some(c) => if n == 0{println!("{}", c);break;}
//             _=>{break;}
//         }
//         n -= 1;
//     }
// }

// 문자열 -> 문자 추출
// fn main() {
//     let s = "ab12가12😍12";// 4 3 2 4 2 => 15
//
//     // println!("{:?}", s.as_bytes());
//
//     for i in 0..s.len(){
//         println!("{} : {}",i , s.as_bytes()[i]);
//     }
// }
