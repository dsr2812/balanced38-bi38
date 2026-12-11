//! Show the zero-free names and the checked conversion.
use bi38::Bi38;

fn main() {
    for n in [0u64, 1, 38, 39, 40] {
        match Bi38::try_from_u64(n) {
            Some(name) => println!("{n:>2} -> {name}  (checked {})", name.checked_to_u64().unwrap()),
            None => println!("{n:>2} -> None (zero has no name)"),
        }
    }
}
