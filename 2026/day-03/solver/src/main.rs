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

fn part_1(matrix: &Vec<Vec<bool>>) -> u16 {
    let mut count: u16 = 0;

    let rows = matrix.len();
    let cols = matrix.first().map_or(0, |row| row.len());

    for x1 in 0..rows {
        for x2 in (x1 + 1)..rows {
            for y1 in 0..cols {
                for y2 in (y1 + 1)..cols {
                    if x2 - x1 != y2 - y1 {
                        continue;
                    }

                    if matrix[x1][y1]
                        && matrix[x1][y2]
                        && matrix[x2][y1]
                        && matrix[x2][y2]
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn point_exists(x: i32, y: i32, rows: i32, cols: i32, matrix: &Vec<Vec<bool>>) -> bool {
    x >= 0 && x < rows && y >= 0 && y < cols && matrix[x as usize][y as usize]
}

fn part_2(matrix: &Vec<Vec<bool>>) -> u16 {
    let mut count: u16 = 0;

    let rows = matrix.len() as i32;
    let cols = matrix.first().map_or(0, |row| row.len()) as i32;

    let mut points: Vec<(i32, i32)> = Vec::new();
    for (i, row) in matrix.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell {
                points.push((i as i32, j as i32));
            }
        }
    }

    for &(x1, y1) in &points {
        for &(x2, y2) in &points {
            if (x1, y1) == (x2, y2) {
                continue;
            }

            let (dx, dy) = (x2 - x1, y2 - y1);
            let (x3, y3) = (x2 - dy, y2 + dx);
            let (x4, y4) = (x1 - dy, y1 + dx);

            if point_exists(x3, y3, rows, cols, &matrix)
                && point_exists(x4, y4, rows, cols, &matrix) 
            {
                count += 1;
            }
        }
    }

    count / 4
}

fn main() -> Result<(), io::Error> {
    let args: Vec<String> = env::args().collect();

    let Some(path) = args.get(1) else {
        eprintln!("Provide `task.txt` file as first positional argument");
        std::process::exit(1);
    };

    let matrix = parse(path)?;

    let part_1_result = part_1(&matrix);
    let part_2_result = part_2(&matrix);

    println!("Part 1: {part_1_result}");
    println!("Part 2: {part_2_result}");

    Ok(())
}
