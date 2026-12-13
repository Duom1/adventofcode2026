use std::collections::VecDeque;

fn main() {
    let input = "ogovovbbvooobbvorgogbgvrovgogvgvrgvggvrgvbrbvvgroooooooovvgrvgvggoboobgggobrvgooogggoogobbvogggobvovoggvgogvrogrogobbboggvogooggogobogvggbvgovoobgvggoooobrrrorovggoorgogggooovooogvbvgrgrgrobovrgvggbbborgvgbvogovvogvvvvogvvrorbgvbvvgbrvrgobvbvvoogvbvvvvrovrggvbvobgovgogovovbbggrrggvvvggggggovgbrgoogbrrgoooorvgvgbgorrogobbobrgvbogovgogrgvgovrovogvovgoorobrovbbgoggvvgorvoorogggooogovrbroogobrovvgggrobrvvoogrvgoogvgoggoobogovvggvvbogbgboooogrogoovogrovgoggogvbovogvooobvggggrobgovrgggovogogggobggbovrobrgovobggvgrvovobgvvbgvrvbvoovogvogobvgrgovogvooggbovobvggvorrgvrgovogrvbgogvvbbrbovrrovgvgbovggrbgrgborgbvovoobovgboogroogrvrgobogrbvoovggoogvoovvovgbovgogobgvvvrbgbgrvgoooovorvvbbrrroobogogvbvgbvooggrgvvggvrvrorbvgvooggrbbrogbovvbgoggovvgobobrbvgvoboggbgogovgoobvvgooooobovoobvgrbgroggorovvgoggogvororvggbrrbbvrvorogoorvrgorbrvrgrgboovvoroorrvrrgogooogvvgbvgogorrggbgogobgboooogrvovbvoooggvvrgobroogovvrgoggvrgoooogroovogrbvgoobggggobgvgovgvovbvgorgobgvrggbgboggooorvvoobobvggbgogorbvvrvovgggrg";
    // let input = "vbgyor";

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
        // println!(
        //     "stopped on {} with {} steps instruction {}",
        //     sliding_window.get(0).unwrap(),
        //     steps,
        //     i
        // );
    }

    println!("part 1 steps taken: {}", steps);
}
