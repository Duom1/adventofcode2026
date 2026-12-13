use std::collections::VecDeque;

fn main() {
    let input = "ogovovbbvooobbvorgogbgvrovgogvgvrgvggvrgvbrbvvgroooooooovvgrvgvggoboobgggobrvgooogggoogobbvogggobvovoggvgogvrogrogobbboggvogooggogobogvggbvgovoobgvggoooobrrrorovggoorgogggooovooogvbvgrgrgrobovrgvggbbborgvgbvogovvogvvvvogvvrorbgvbvvgbrvrgobvbvvoogvbvvvvrovrggvbvobgovgogovovbbggrrggvvvggggggovgbrgoogbrrgoooorvgvgbgorrogobbobrgvbogovgogrgvgovrovogvovgoorobrovbbgoggvvgorvoorogggooogovrbroogobrovvgggrobrvvoogrvgoogvgoggoobogovvggvvbogbgboooogrogoovogrovgoggogvbovogvooobvggggrobgovrgggovogogggobggbovrobrgovobggvgrvovobgvvbgvrvbvoovogvogobvgrgovogvooggbovobvggvorrgvrgovogrvbgogvvbbrbovrrovgvgbovggrbgrgborgbvovoobovgboogroogrvrgobogrbvoovggoogvoovvovgbovgogobgvvvrbgbgrvgoooovorvvbbrrroobogogvbvgbvooggrgvvggvrvrorbvgvooggrbbrogbovvbgoggovvgobobrbvgvoboggbgogovgoobvvgooooobovoobvgrbgroggorovvgoggogvororvggbrrbbvrvorogoorvrgorbrvrgrgboovvoroorrvrrgogooogvvgbvgogorrggbgogobgboooogrvovbvoooggvvrgobroogovvrgoggvrgoooogroovogrbvgoobggggobgvgovgvovbvgorgobgvrggbgboggooorvvoobobvggbgogorbvvrvovgggrg";

    let mut sliding_window = VecDeque::new();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    for i in waypoints.iter() {
        sliding_window.push_back(*i);
    }

    let mut steps = 0;

    for i in input.chars() {
        loop {
            let popped = sliding_window.pop_front().unwrap();
            sliding_window.push_back(popped);
            steps += 1;
            if i == *sliding_window.get(0).unwrap() {
                break;
            }
        }
    }

    println!("part 1 steps taken: {}", steps);

    let mut amounts = [0, 0, 0, 0, 0, 0];

    for i in input.chars() {
        match i {
            'r' => amounts[0] += 1,
            'o' => amounts[1] += 1,
            'y' => amounts[2] += 1,
            'g' => amounts[3] += 1,
            'b' => amounts[4] += 1,
            'v' => amounts[5] += 1,
            _ => panic!("there shoud be no other characters than `roygbv`"),
        }
    }

    // print!(
    //     "r: {}\no: {}\ny: {}\ng: {}\nb: {}\nv: {}\n",
    //     amounts[0], amounts[1], amounts[2], amounts[3], amounts[4], amounts[5],
    // );

    let mut input = String::new();

    for _ in 0..amounts[0] {
        input.push('r');
    }
    for _ in 0..amounts[1] {
        input.push('v');
    }
    for _ in 0..amounts[2] {
        input.push('b');
    }
    for _ in 0..amounts[3] {
        input.push('g');
    }
    for _ in 0..amounts[4] {
        input.push('y');
    }
    for _ in 0..amounts[5] {
        input.push('o');
    }

    // println!("{}", inout);

    let mut sliding_window = VecDeque::new();
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    for i in waypoints.iter() {
        sliding_window.push_back(*i);
    }

    let mut steps = 0;

    for i in input.chars() {
        loop {
            let popped = sliding_window.pop_front().unwrap();
            sliding_window.push_back(popped);
            steps += 1;
            if i == *sliding_window.get(0).unwrap() {
                break;
            }
        }
    }

    println!("part 2 steps taken: {}", steps);
}
