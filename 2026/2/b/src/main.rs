use std::collections::HashMap;

fn sorter(str: &str) -> String {
    let mut freq = HashMap::new();
    for ch in str.chars() {
        *freq.entry(ch).or_insert(0) += 1;
    }
    println!("{:?}", freq);
    let mut newstr = "".to_owned();
    for ch in vec!['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = freq.entry(ch).or_insert(0);
        loop {
            if *count <= 0 {
                break;
            } else {
                *count -= 1;
            }
            newstr = newstr + ch.to_string().as_str();
        }
    }
    newstr.to_owned()
}
fn main() {
    let tape = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let inputstring = "roygbvroygbvroygbv";
    let newstr1 = sorter(inputstring);
    let newstr = newstr1.as_str();
    println!("{newstr}");
    let mut i = 0;
    let mut count = 0;
    let mut realans = 0;
    for ch in newstr.chars() {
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
