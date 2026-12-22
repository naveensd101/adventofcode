use std::io::stdin;

fn exists(point: &(i32, i32), coordinates: &Vec<(i32, i32)>) -> bool {
    for possible in coordinates {
        if possible.0 == point.0 && possible.1 == point.1 {
            return true;
        }
    }
    return false;
}

fn count_squares(coords: &Vec<(i32, i32)>) -> i32 {
    // coords := Vec<(x, y)>
    let mut count = 0;
    let n = coords.len();
    for i in 0..n {
        for j in i + 1..n {
            let one = coords[i];
            let two = coords[j];
            // println!("one={:?}, two={:?}", one, two);
            let v = (one.0 - two.0, one.1 - two.1);
            let vdash = (-1 * v.1, v.0);
            let vdashdash = (v.1, -1 * v.0);
            let h1 = (vdash.0 + one.0, vdash.1 + one.1);
            let h2 = (vdash.0 + two.0, vdash.1 + two.1);
            if exists(&h1, coords) && exists(&h2, coords) {
                count += 1;
            }
            let h3 = (vdashdash.0 + one.0, vdashdash.1 + one.1);
            let h4 = (vdashdash.0 + two.0, vdashdash.1 + two.1);
            if exists(&h3, coords) && exists(&h4, coords) {
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let mut line;
    let mut trimmedline;
    let mut coordinates = vec![];
    let mut i = 0;
    loop {
        line = String::new();
        let bytes = stdin().read_line(&mut line).expect("burn");
        if bytes == 0 {
            break;
        } else {
            trimmedline = line.trim();
        }
        let mut j = 0;
        for ch in trimmedline.chars() {
            if ch == '#' {
                coordinates.push((j, i));
            }
            j += 1;
        }
        i += 1;
    }

    println!("{:?}", count_squares(&coordinates) / 4);

    return;
}
