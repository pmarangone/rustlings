// functions3.rs
//
// Execute `rustlings hint functions3` or use the `hint` watch subcommand for a
// hint.

fn main() {
    call_me(Some(3));
}

fn call_me(num: Option<u32>) {
    let num = num.unwrap_or(2);
    for i in 0..num {
        println!("Ring! Call number {}", i + 1);
    }
}
