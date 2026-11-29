#[derive(Debug)]
struct GasStation {
    snack_count: u32,
    manager: String,
    employee_count: u32,
}

fn main() {
    let mut points = [3, 8, 1, 11, 5];
    println!("{:?}", points.is_sorted());

    points.sort();

    println!("{points:?}");

    let mut exercises = ["squat", "bench", "deadlift"];

    exercises.sort();

    println!("{exercises:?}");

    let mobil = GasStation {
        snack_count: 100,
        manager: String::from("MegMobil"),
        employee_count: 3,
    };

    let exxon = GasStation {
        snack_count: 130,
        manager: String::from("Exxon"),
        employee_count: 4,
    };

    let shell = GasStation {
        snack_count: 50,
        manager: String::from("Shell"),
        employee_count: 2,
    };

    let mut stops = [mobil, exxon, shell];

    stops.sort_by_key(|station| -(station.snack_count as i32));

    println!("{stops:?}");
}
