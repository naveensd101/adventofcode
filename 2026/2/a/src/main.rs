fn main() {
    let tape = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let inputstring = "vbgyor";
    let mut i = 0;
    let mut count = 0;
    let mut realans = 0;
    for ch in inputstring.chars() {
        loop {
            i += 1;
            i %= 6;
            count += 1;
            if tape[i] == ch {
                println!("dbg:i={i}, count={count}, ch={ch}");
                realans += count;
                count = 0;
                break;
            }
        }
    }
    println!("{realans}");
}
