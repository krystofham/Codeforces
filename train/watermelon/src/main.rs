use proconio::input;
fn main() {
    input! {
        n: i8,
    }
    if n%2 == 0 && n != 2 {
        println!("YES");
    } else {
        println!("NO");
    }
}
