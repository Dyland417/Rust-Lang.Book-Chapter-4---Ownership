fn main() {
    let x: i32 = 5;
    let y: i32 = x;     // Copy (stack data, cheap)

    let s1: String = String::from("hello");
    let s2: String = s1.clone();    // Clone (s1 is still valid!)
}