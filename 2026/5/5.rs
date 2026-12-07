fn press_button(button: &str, x: usize) -> usize {
    return match button.len() {
        3 => x * 10 + button.chars().nth(1).unwrap().to_digit(10).unwrap() as usize,
        4 => {
            if button.chars().nth(1).unwrap() == '*' {
                x * button.chars().nth(2).unwrap().to_digit(10).unwrap() as usize
            } else {
                x / button.chars().nth(2).unwrap().to_digit(10).unwrap() as usize
            }
        }
        5 => format!("{:o}", x).parse().unwrap(),
        _ => {
            if button == "[bksp]" {
                x / 10
            } else {
                x.to_string()
                    .chars()
                    .map(|c| {
                        if c == button.chars().nth(1).unwrap() {
                            button.chars().nth(4).unwrap()
                        } else {
                            c
                        }
                    })
                    .collect::<String>()
                    .parse()
                    .unwrap()
            }
        }
    };
}

fn first() {
    let mut nums_1 = Vec::from([0]);
    let mut nums_2 = Vec::from([0]);
    let mut nums_3 = Vec::from([0]);

    for button_1 in INPUT {
        let x = press_button(button_1, 0);
        if !nums_1.contains(&x) {
            nums_1.push(x);

            for button_2 in INPUT {
                let y = press_button(button_2, x);
                if !nums_1.contains(&y) && !nums_2.contains(&y) {
                    nums_2.push(y);

                    for button_3 in INPUT {
                        let z = press_button(button_3, y);
                        if !nums_1.contains(&z) && !nums_2.contains(&z) && !nums_3.contains(&z) {
                            nums_3.push(z);
                        }
                    }
                }
            }
        }
    }

    let sum_1 = nums_1.iter().sum::<usize>();
    let sum_2 = nums_2
        .iter()
        .filter(|item| !nums_1.contains(item))
        .sum::<usize>();
    let sum_3 = nums_3
        .iter()
        .filter(|item| !nums_1.contains(item) && !nums_2.contains(item))
        .sum::<usize>();
    let sum = sum_1 + sum_2 + sum_3;
    println!("{}", sum);
}

fn _second(x: usize, nums: &mut Vec<usize>) {
    for button in INPUT {
        let z = press_button(button, x);

        if z < 10000 && !nums.contains(&z) {
            nums.push(z);
            _second(z, nums);
        }
    }
}

fn second() {
    let mut nums = Vec::from([0]);
    _second(0, &mut nums);

    println!("{}", nums.iter().sum::<usize>());
}

fn main() {
    first();
    second();
}

const _INPUT: [&str; 6] = ["[9]", "[*9]", "[/2]", "[1->9]", "[oct]", "[bksp]"];

const INPUT: [&str; 9] = [
    "[/2]", "[0->1]", "[1->9]", "[bksp]", "[*5]", "[2]", "[9]", "[*8]", "[oct]",
];
