use std::env;
use std::fs;
use std::io;

// bitflag for each color
const WILD:   u8 = 1 << 0; // 0000 0001
const RED:    u8 = 1 << 1; // 0000 0010
const ORANGE: u8 = 1 << 2; // 0000 0100
const YELLOW: u8 = 1 << 3; // 0000 1000
const GREEN:  u8 = 1 << 4; // 0001 0000
const BLUE:   u8 = 1 << 5; // 0010 0000
const VIOLET: u8 = 1 << 6; // 0100 0000

// bitmask for colors only, skipping wildcard
const COLORS: u8 = 0b0111_1110;

fn parse(path: &str) -> Result<Vec<Vec<u8>>, io::Error> {
    let text = fs::read_to_string(path)?;

    let barcodes = text
        .lines()
        .map(|line| {
            line.chars()
                .map(|ch| match ch {
                    '?' => Ok(WILD),
                    'r' => Ok(RED),
                    'o' => Ok(ORANGE),
                    'y' => Ok(YELLOW),
                    'g' => Ok(GREEN),
                    'b' => Ok(BLUE),
                    'v' => Ok(VIOLET),
                    other => Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("unexpected symbol: {other:?}"),
                    )),
                })
                .collect::<Result<Vec<u8>, io::Error>>()
        })
        .collect::<Result<Vec<Vec<u8>>, io::Error>>()?;

    Ok(barcodes)
}

fn solve(barcodes: &[Vec<u8>], joined: bool) -> u32 {
    let input: &[Vec<u8>] = if joined {
        &vec![barcodes.concat()]
    } else {
        barcodes
    };

    let mut count: u32 = 0;

    for barcode in input {
        for i in 1..=barcode.len() {
            // create a slider for each offset possible:
            // barcode.len() = 6 -> create sliders with 1, 2, 3, 4, 5, 6 slots
            let mut slider = vec![0u8; i];

            // for each color in original barcode
            for (j, &color) in barcode.iter().enumerate() {
                // for each color in the slider (wraps back to start when barcode i > slider.len())
                // OR the current barcode bit into slider slot

                // first pass will just fill the slider with whatever barcode holds
                //
                // for example
                // barcode = 0000 0010, 0000 0100, 0000 1000, 0000 0001, 0010 0000
                // slider = 0000 0000, 0000 0000, 0000 0000
                //
                // after first pass (j from 1 to 3 - all 3 slider values filled)
                // slider = 0000 0010, 0000 0100, 0000 1000
                //
                // after second pass (j from 4 to 5 - only 2 slider values filled)
                // slider = 0000 0011, 0010 0100, 0000 1000
                slider[j % i] |= color;
            }

            if slider.iter().all(|&s| (s & COLORS).count_ones() <= 1) {
                // based on slider we've made before, search for collisions:
                // since each color is a bit flag, in bits 2-7 (-XXX XXX-) should be ONLY single `1`
                // the wildcard bit will fall into first bit - we don't account for it at all
                // any same color will result in same value - i.e.:
                //     RED + RED = 0000 0010 | 0000 0010 => still 0000 0010 with single `1` in -XXX XXX- bits
                //
                // hence, if inside COLORS mask (-XXX XXX-) we have single `1` or no `1` at all - there was no
                // color collisions in any iteration
                count += i as u32;

                // since we're searching for lowest possible slider, while iterating from 1 to barcode.len()
                // exit on first found slider that passes the check
                break;
            }
        }
    }

    count
}

fn main() -> Result<(), io::Error> {
    let args: Vec<String> = env::args().collect();

    let Some(path) = args.get(1) else {
        eprintln!("usage: cargo run -- path_to_task_file.txt");
        std::process::exit(1);
    };

    let barcodes = parse(path)?;

    let part_1 = solve(&barcodes, false);
    let part_2 = solve(&barcodes, true);

    println!("Part 1: {part_1}");
    println!("Part 2: {part_2}");

    Ok(())
}
