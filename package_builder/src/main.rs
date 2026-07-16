fn pick<'a>(c: bool, a: &'a i32, b: &'a i32) -> &'a i32 {
    if c { a } else { b }
}

// fn pick(c: bool, a: &i32, b: &i32) -> i32 {
//     if c { *a } else { *b }
// }


#[derive(Debug)]
enum Language {
    Rust,
    Java,
    Perl,
}

#[derive(Clone, Debug)]
struct Dependency {
    name: String,
    version_expression: String,
}

#[derive(Debug)]
struct Package {
    name: String,
    version: String,
    authors: Vec<String>,
    dependencies: Vec<Dependency>,
    language: Option<Language>,
}

impl Package {
    fn as_dependency(&self)-> Dependency {
        Dependency { name: self.name.clone(), version_expression: self.version.clone() }
    }
}

struct PackageBuilder(Package);

impl PackageBuilder {
    fn new(name: impl Into<String>) -> Self {
        Self(Package { name: name.into(), version: "o.1".into(), authors: Vec::new(), dependencies: Vec::new(), language: None })
    }

    fn version(mut self, version: impl Into<String>) -> Self {
        self.0.version = version.into();
        self
    }

    fn authors(mut self, authors: impl Into<String>) -> Self {
        self.0.authors.push(authors.into());
        self
    }

    fn dependencies(mut self, dependency: Dependency) -> Self {
        self.0.dependencies.push(dependency);
        self
    }

    fn language(mut self, language: Language) -> Self {
        self.0.language = Some(language);
        self
    }

    fn build(self) -> Package {
        self.0
    }
    
    
}

fn main(){

    let base64 = PackageBuilder::new("base64")
        .version("0.12")
        .build();

    // dbg!(&base64);
    // println!("{base64:?}");

    let log = PackageBuilder::new("log")
        .version("0.50")
        .language(Language::Rust)
        .build();

    // println!("{log:?}");

    let package = PackageBuilder::new("serde")
        .version("1.0")
        .authors("Zac")
        .authors("Tech")
        .dependencies(base64.as_dependency())
        .dependencies(log.as_dependency())
        .language(Language::Perl)
        .language(Language::Java)
        .build();

    println!("{package:?}");

    let x = package.language;
    match x {
        Some(a) => println!("{a:?}"),
        None => todo!(),
    }

}

// // Move
// fn take_ownership(s: String) -> usize {
//     s.len()
// }
// // Borrow
// fn borrow_str(s: &str) -> usize {
//     s.len()
// }
// // A function returning a reference needs lifetimes to relate Intput to Output
// fn first<'a>(m: &'a str, n: &'a str) -> (&'a str, &'a str) { (m,n) }

// // Interior mutability - single threaded
// use std::cell::RefCell;

// struct Counter {
//     inner: RefCell<u32>,
// }

// impl Counter {

//     fn inc(&self, v: u32){
//         *self.inner.borrow_mut() += v;
//     }
//     fn incv(&self, v: u32){
//         *self.inner.borrow_mut() += v;
//     }


//     fn get(&self) -> u32 {
//         *self.inner.borrow()
//     }
    
// }

// fn main(){
//     let s = String::from("Hello");
//     let moved_len = take_ownership(s); // s moved; You cannot use s after this
//     println!("{moved_len}");

//     let t = String::from("world");
//     let borrowed_len = borrow_str(&t);
//     println!("t is used in borrowed_len: {borrowed_len}, and t is still usable: {t}");

//     let a = "Alpha"; let b = "Beta";
//     let x = first(a, b);
//     println!("first = {x:?}");

//     let c = Counter { inner: RefCell::new(0)};
//     c.inc(2);
//     c.incv(2);
//     c.inc(2);
//     println!("conter = {}", c.get());
// }

// // struct Counter {
// //     inner: u32,
// // }

// // impl Counter {

// //     fn inc(&mut self, v: u32){
// //         self.inner += v;
// //     }
// //     fn incv(&mut self, v: u32){
// //         self.inner += v;
// //     }


// //     fn get(self) -> u32 {
// //         self.inner
// //     }
    
// // }

// // fn main(){
// //     let s = String::from("Hello");
// //     let moved_len = take_ownership(s); // s moved; You cannot use s after this
// //     println!("{moved_len}");

// //     let t = String::from("world");
// //     let borrowed_len = borrow_str(&t);
// //     println!("t is used in borrowed_len: {borrowed_len}, and t is still usable: {t}");

// //     let a = "Alpha"; let b = "Beta";
// //     let x = first(a, b);
// //     println!("first = {x:?}");

// //     let mut c = Counter { inner: 0};
// //     c.inc(2);
// //     c.incv(2);
// //     c.inc(2);
// //     println!("conter = {}", c.get());
// // }