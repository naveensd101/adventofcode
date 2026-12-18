use std::io::stdin;

fn find_right_candidates(
    point: &(i32, i32),
    coordinates: &Vec<(i32, i32)>,
) -> Option<Vec<(i32, i32)>> {
    let mut candidates = vec![];
    for possible in coordinates {
        if possible.0 == point.0 && possible.1 > point.1 {
            candidates.push(possible.clone());
        }
    }
    if candidates.len() == 0 {
        None
    } else {
        Some(candidates)
    }
}

fn exists(point: &(i32, i32), coordinates: &Vec<(i32, i32)>) -> bool {
    for possible in coordinates {
        if possible.0 == point.0 && possible.1 == point.1 {
            return true;
        }
    }
    return false;
}

fn find_squares(coordinates: &Vec<(i32, i32)>) -> i32 {
    let mut ans = 0;
    for point in coordinates {
        let candidates = find_right_candidates(point, coordinates);
        let count = match candidates {
            Some(v) => {
                let mut tmp_cnt = 0;
                for rightpoints in v {
                    let x = rightpoints.1 - point.1;
                    if exists(&(point.0, point.1 + x), coordinates)
                        && exists(&(point.0 + x, point.1), coordinates)
                        && exists(&(point.0 + x, point.1 + x), coordinates)
                    {
                        tmp_cnt += 1;
                    }
                }
                tmp_cnt
            }
            None => 0,
        };
        ans += count;
    }
    ans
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
                coordinates.push((i, j));
            }
            j += 1;
        }
        i += 1;
    }

    println!("{}", find_squares(&coordinates));

    return;
}
