use std::io;
use rand::RngExt;

pub fn random_walk(){
    println!("nhập vị trí x ban đầu:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let x: i32 = input.trim().parse().unwrap();
    println!("nhập vị trí y ban đầu:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let y: i32 = input.trim().parse().unwrap();
    println!("nhập số bước chạy:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let k: i32 = input.trim().parse().unwrap();
    let mut position:(i32,i32) = (x,y);
    let mut rng = rand::rng();
    let mut loops:i32=0;
    println!("đang chạy");
    while loops<k && position!=(0,0) {
        match rng.random_range(1..=4) {
            1 => position = (position.0+1,position.1),
            2 => position = (position.0-1, position.1),
            3 => position = (position.0,position.1+1),
            4 => position = (position.0, position.1-1),
            _ => {}
        }
        loops += 1;
    }
    if position == (0,0) {
        println!("về được nhà (0,0)");
        println!("({},{})",position.0,position.1);
    }else {
        println!("không về được nhà");
        println!("({},{})",position.0,position.1);
    }
}