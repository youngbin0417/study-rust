use core::num;
use std::io;

fn main() {
    /*
    println!("첫번째 숫자를 입력하세요: ");
    let mut input1:String=String::new();
    io::stdin().read_line(&mut input1).expect("첫번째 값 입력 실패");
    let num1:f64=input1.trim().parse().expect("유효하지 않은 숫자입니다.");

    println!("두번째 숫자를 입력하세요: ");
    let mut input2:String=String::new();
    io::stdin().read_line(&mut input2).expect("두번째 값 입력 실패");
    let num2:f64=input2.trim().parse().expect("유효하지 않은 숫자입니다."); 
    
    let result=num1+num2;
    println!("두 수의 합은: {} + {} = {}", num1, num2, result);
    */

    /*
    let mut count =0;

    while count<=5 {
        println!("while문 반복 횟수: {}", count);
        count+=1;
    }*/

    let numbers = [1, 2, 3, 4, 5];

    for num in numbers.iter() {
        println!("배열 요소: {}", num);
    }

}

