fn find(x: usize, seed: &str) -> char {
    if x < seed.len() {
        return seed.chars().nth(x).unwrap();
    }

    let tail_pos = x - seed.len();
    let step = ((1 + 8 * tail_pos).isqrt() - 1) / 2 + 1;
    let step_end = (step * (step + 1)) / 2 - 1;
    let pos = (step - 1) + (step_end - tail_pos);
    return find(pos, seed);
}

fn first() {
    let (seed, start, range) = INPUT;
    let start_index = start - 1;
    println!(
        "{}",
        (start_index..start_index + range)
            .map(|x| find(x, seed))
            .collect::<String>()
    );
}

fn second() {
    let (seed, start, range) = INPUT;
    let start_index = start - 1 + 100000000000000;
    println!(
        "{}",
        (start_index..start_index + range)
            .map(|x| find(x, seed))
            .collect::<String>()
    );
}

fn main() {
    first();
    second();
}

//     *
// abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc

const _INPUT: (&str, usize, usize) = ("abcde", 60, 8);
const INPUT: (&str, usize, usize) = ("bwqmgcjh", 1334, 16);
