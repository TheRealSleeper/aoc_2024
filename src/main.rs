// use rayon::prelude::*;
use crate::aoc_utils::Direction;
use std::fs::read_to_string;
// use std::sync::{Arc, Mutex};

#[allow(dead_code)]
mod aoc_utils;

#[cfg(test)]
mod tests;

fn main() {
    let args = aoc_utils::Args::get();
    let sample1 = read_to_string("sample1.txt").expect("Unable to read file");
    let sample2 = read_to_string("sample2.txt").expect("Unable to read file");

    let content = args
        .path
        .map(|p| read_to_string(&p).expect("input: Could not open file"));

    if args.part1 {
        println!(
            "{}",
            if args.sample {
                part1(&sample1)
            } else {
                part1(content.as_deref().expect("No input file was opened"))
            }
        )
    }

    if args.part2 {
        println!(
            "{}",
            if args.sample {
                part2(&sample2)
            } else {
                part2(content.as_deref().expect("No input file was opened"))
            }
        )
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Object {
    Wall,
    Space,
}

fn part1(_input: &str) -> isize {
    let mut start = None;
    let mut end = None;
    let direction = Direction::Right;
    // let mut scores = Vec::new();
    let score = 0;
    let maze = _input
            .lines()
            .enumerate()
            .map(|(y, l)| {
                l.chars()
                    .enumerate()
                    .map(|(x, c)| match c {
                        '#' => Object::Wall,
                        '.' => Object::Space,
                        'S' => {
                            start = Some((y, x));
                            Object::Space
                        }
                        'E' => {
                            end = Some((y, x));
                            Object::Space
                        }
                        _ => panic!("Unknown character in input"),
                    })
                    .collect()
            })
            .collect::<Vec<Vec<_>>>();

    let mut checked_positions = vec![vec![false; maze[0].len()]; maze.len()];

    let position = aoc_utils::Coord {
        x: start.expect("No start position found").1,
        y: start.expect("No start position found").0,
        max_x: maze[0].len(),
        max_y: maze.len(),
    };
    checked_positions[position] = true;
    let end = end.expect("No end position found");
    let mut min_score = isize::MAX;

    step(
        &maze,
        checked_positions.clone(),
        position,
        // &mut scores,
        score,
        direction,
        end,
        &mut min_score
    );

    min_score
}

fn step(
    maze: &Vec<Vec<Object>>,
    mut checked_positions: Vec<Vec<bool>>,
    position: aoc_utils::Coord,
    // scores: &mut Vec<isize>,
    score: isize,
    direction: Direction,
    end: (usize, usize),
    min_score: &mut isize
) {
    use Object::*;

    if score >= *min_score {
        return;
    }

    if (position.y, position.x) == end {
        if score < *min_score {
            *min_score = score;
        }
        for (y, l) in maze.iter().enumerate() {
            for (x, c) in l.iter().enumerate() {
                if (x, y) == (position.x, position.y) {
                    print!("R");
                } else {
                    print!(
                        "{}",
                        match c {
                            Space =>
                                if checked_positions[y][x] {
                                    '*'
                                } else {
                                    '.'
                                },
                            Wall => '#',
                        }
                    );
                }
            }
            print!("\n");
        }
        println!("{score}\n");
        return;
    }

    // println!(
    //     "At line {}, column {}, facing {}",
    //     position.y, position.x, direction
    // );

    // for (y, l) in maze.iter().enumerate() {
    //     for (x, c) in l.iter().enumerate() {
    //         if (x, y) == (position.x, position.y) {
    //             print!("R");
    //         } else {
    //             print!("{}", match c {
    //                 Space => '.',
    //                 Wall => '#'
    //             });
    //         }
    //     }
    //     print!("\n");
    // }
    // println!("\n");
    // std::thread::sleep(std::time::Duration::from_millis(100));

    // let mut funcs: Vec<Box<dyn FnOnce() + Send>> = Vec::with_capacity(2);

    if maze[position.pos_neighbor(direction).unwrap()] == Object::Space
        && !checked_positions[position.pos_neighbor(direction).unwrap()]
    {
        checked_positions[position.pos_neighbor(direction).unwrap()] = true;
        // {
        //     let maze = maze.clone();
        //     let checked_positions = checked_positions.clone();
        //     let position = position;
        //     let scores = scores.clone();
        //     let direction = direction;
        //     let end = end;

            // funcs.push(Box::new(move || {
                step(
                    maze,
                    checked_positions.clone(),
                    position.pos_neighbor(direction).unwrap(),
                    // scores,
                    score + 1,
                    direction,
                    end,
                    min_score
                );
            // }));
        // }
        checked_positions[position.pos_neighbor(direction).unwrap()] = false;
    }

    if maze[position.pos_neighbor(direction.left()).unwrap()] == Object::Space
        && !checked_positions[position.pos_neighbor(direction.left()).unwrap()]
    {
        checked_positions[position.pos_neighbor(direction.left()).unwrap()] = true;
        // {
        //     let maze = maze.clone();
        //     let checked_positions = checked_positions.clone();
        //     let position = position;
        //     let scores = scores.clone();
        //     let direction = direction;
        //     let end = end;

            // funcs.push(Box::new(move || {
                step(
                    maze,
                    checked_positions.clone(),
                    position.pos_neighbor(direction.left()).unwrap(),
                    // scores,
                    score + 1001,
                    direction.left(),
                    end,
                    min_score
                );
            // }));
        // }
        checked_positions[position.pos_neighbor(direction.left()).unwrap()] = false;
    }

    if maze[position.pos_neighbor(direction.right()).unwrap()] == Object::Space
        && !checked_positions[position.pos_neighbor(direction.right()).unwrap()]
    {
        checked_positions[position.pos_neighbor(direction.right()).unwrap()] = true;
        step(
            maze,
            checked_positions.clone(),
            position.pos_neighbor(direction.right()).unwrap(),
            // scores,
            score + 1001,
            direction.right(),
            end,
            min_score
        );
    }

    // rayon::join(
    // funcs.pop().unwrap_or(Box::new(|| {}))();
    // funcs.pop().unwrap_or(Box::new(|| {}))();
    // );
}

fn part2(_input: &str) -> isize {
    todo!()
}
