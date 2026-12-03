pub fn main() {
    let input = std::fs::read_to_string("inputs/day2.txt").expect("couldn't read day2 input");
    let input = input.trim(); // spent 3h realising that it was reading a newline at the end.
    print!("part 1 ans: ");
    robot(&input);

    print!("part 2 ans: ");
    let longest_prog = rearrage_program(input);
    robot(&longest_prog);
}

/// takes in a program, outputs the distance travelled by the program
fn robot(prog: &str) -> i32 {
    let mut dist = 0;
    let mut current_wp = 'r';

    for c in prog.chars() {
        dist += get_distance(&current_wp, &c) + 1;
        current_wp = c;
    }

    println!("dist: {}", dist);
    dist
}

fn get_distance(cur_wp: &char, target_wp: &char) -> i32 {
    let wp = "roygbv"
        .chars()
        .cycle()
        .skip("roygbv".find(*cur_wp).expect("bad char") + 1)
        .take(6)
        .collect::<String>();

    wp.find(*target_wp)
        .unwrap_or_else(|| panic!("{} -> {}", cur_wp, target_wp))
        .try_into()
        .unwrap()
}

// --- part 2 ---

/// since the max distance we can go is 6 which is travelling to the same
/// char as the current one.
/// we since the initial waypoint is r our new prog starts with r.
/// once we've travelled all of one letter, we go to the next furthest letter.
/// so we rebuild the string in reverse order.
fn rearrage_program(prog: &str) -> String {
    let r = get_count(prog, 'r');
    let o = get_count(prog, 'o');
    let y = get_count(prog, 'y');
    let g = get_count(prog, 'g');
    let b = get_count(prog, 'b');
    let v = get_count(prog, 'v');

    let mut res = String::new();

    res.push_str(&"r".repeat(r));
    res.push_str(&"v".repeat(v));
    res.push_str(&"b".repeat(b));
    res.push_str(&"g".repeat(g));
    res.push_str(&"y".repeat(y));
    res.push_str(&"o".repeat(o));

    res
}

fn get_count(string: &str, target: char) -> usize {
    string.chars().filter(|&c| c == target).count()
}

