use std::f32::consts::PI;
use std::fs::File;
use std::io::{self, Read};


fn long<'b>(x: &'b str, y: &'b str) -> &'b str {
    if x.len() > y.len(){
        x
    } else {
        y
    }
}

struct User {
    id: u32,
    name: String,
    email: String,
}

struct Color(u8, u8, u8);
struct Agr;

enum IpAddr{
    V4,
    V6,
}

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];

    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

pub trait Summary {
    fn summarize(&self) -> String;
    
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

fn main(){
    let s = String::from("hello");
    println!("{s:?}");

    let mut a = 4;

    a = 5;

    println!("a: {a}");

    let s1 = String::from("hello");
    let s2 = String::from("world");

    let r = long(s1.as_str(), s2.as_str());
    println!("longer: {r}");
    println!("s1: {s1}");
    println!("s2: {s2}");

    match File::open("hello.txt") {
        Ok(mut file) => {
            let mut con = String::new();
            println!("File Opened:{file:?}");
            file.read_to_string(&mut con);
            println!("File Content: {con}");
        }
        Err(err) => {
            println!("Error: {err}");
        }
    }

    let nums = vec![3,5,2,10];
    let res = largest(&nums);
    println!("Largest: {}", res);


    let article =  NewsArticle {
        headline: String::from("Breaking News!"),
        location: String::from("New York"),
        author: String::from("John Doe"),
        content: String::from("This is a breaking news article."),
    };

    let sum = article.summarize();
    println!("This is the summary: {}", sum);

    // I Love You

    let height = 15;

    for y in 0..height {
        // I
        for x in 0..5 {
            if y == 0 || y == height - 1 || x == 2 {
                print!("*");
            } else {
                print!(" ");
            }
        }

        print!("   ");

        // Heart
        for x in 0..15 {
            let left = (x - 3) * (x - 3) + (y - 3) * (y - 3) <= 9;
            let right = (x - 11) * (x - 11) + (y - 3) * (y - 3) <= 9;
            let bottom = y >= 3 && (x >= y - 3) && (x <= 18 - y);

            if left || right || bottom {
                print!("*");
            } else {
                print!(" ");
            }
        }

        print!("   ");

        // U
        for x in 0..7 {
            if (x == 0 || x == 6) && y < height - 2 {
                print!("*");
            } else if y >= height - 2 && x > 0 && x < 6 {
                print!("*");
            } else {
                print!(" ");
            }
        }

        println!();
    }


    // Sinusoidal function
    let xmax = 200;
    let ymax = 20;
    for y in 0..ymax {
        let mut ydot = String::new();
        for x in 0..xmax {
            let yval = (10.0 + 8.0 * ((8.0 * PI * x as f32) / xmax as f32).sin()).round() as i32;

            // println!("x: {x}, y: {y}, yval: {yval}");
            if y == yval {
                ydot.push_str("*");
            } else {
                ydot.push_str(" ");
            }
        }
        println!("{ydot}");
    }

    // Matrix
    let a = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
    let b = vec![vec![5.0, 6.0], vec![7.0, 8.0]];
    println!("{:?}",  matmul(&a, &b));
    
}

fn dot_product(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b.iter()).map(|(a,b)|a*b).collect()
}

fn matmul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let rows = a.len();
    let cols = b[0].len();
    let mut c = vec![vec![0.0; cols]; rows];
    for i in 0..rows {
        for j in 0..cols {
            for k in 0..a[0].len() {
                c[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    c
}