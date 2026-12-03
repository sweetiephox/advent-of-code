use std::env;
use std::fs;
use std::io;

fn parse(path: &str) -> Result<Vec<Vec<bool>>, io::Error> {
    let text = fs::read_to_string(path)?;

    let matrix = text
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '#' => Ok(true),
                    '.' => Ok(false),
                    other => Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("unexpected symbol: {other:?}"),
                    )),
                })
                .collect::<Result<Vec<bool>, io::Error>>()
        })
        .collect::<Result<Vec<Vec<bool>>, io::Error>>()?;

    Ok(matrix)
}

fn solve(matrix: &[Vec<bool>], rotating: bool) -> u32 {
    let mut count: u32 = 0;

    let rows = matrix.len() as i32;
    let cols = matrix.first().map_or(0, |row| row.len()) as i32;

    // array of coords: [(x1, y1), (x2, y2), ...] where char == `#`
    let mut points: Vec<(i32, i32)> = Vec::new();
    for (i, row) in matrix.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell {
                points.push((i as i32, j as i32));
            }
        }
    }

    // check that point is in matrix boundaries and matrix has `#` at that point
    let point_exists = |x: i32, y: i32| -> bool {
        x >= 0 && x < rows && y >= 0 && y < cols && matrix[x as usize][y as usize]
    };

    for &(x1, y1) in &points {
        for &(x2, y2) in &points {
            // skip when 2 coords are the same point
            if (x1, y1) == (x2, y2) {
                continue;
            }

            // skip rotating shapes for part_1
            if (x1 != x2) && (y1 != y2) && !rotating {
                continue;
            }

            // A = x1y1 = (3, 4);
            // B = x2y2 = (5, 6);
            //
            // v(dx, dy) = (2, 2);
            //
            // C = A + rot(v)
            // C = x3y3 = (x1 - dy, y1 + dx)
            //
            // D = B + rot(v)
            // D = x4y4 = (x2 - dy, y2 + dx)
            //
            // check points C and D are in matrix boundaries
            // check at point C and at point D input matrix has `#`

            let (dx, dy) = (x2 - x1, y2 - y1);
            let (x3, y3) = (x1 - dy, y1 + dx);
            let (x4, y4) = (x2 - dy, y2 + dx);

            if point_exists(x3, y3) && point_exists(x4, y4) {
                count += 1;
            }
        }
    }

    // divide by 4, since we add += 1 for each edge of the square
    count / 4
}

fn main() -> Result<(), io::Error> {
    let args: Vec<String> = env::args().collect();

    let Some(path) = args.get(1) else {
        eprintln!("usage: cargo run -- path_to_task_file.txt");
        std::process::exit(1);
    };

    let matrix = parse(path)?;

    let part_1 = solve(&matrix, false);
    let part_2 = solve(&matrix, true);

    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");

    Ok(())
}
