use crate::aoc_utils::{Coord, Direction};
use pathfinding::prelude::*;
use std::fs::read_to_string;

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

impl std::ops::Index<Direction> for [Object; 4] {
    type Output = Object;
    fn index(&self, index: Direction) -> &Self::Output {
        use Direction::*;
        match index {
            Up => &self[0],
            Down => &self[1],
            Right => &self[2],
            Left => &self[3],
        }
    }
}

fn part1(_input: &str) -> isize {
    let mut start = None;
    let mut end = None;
    let maze = _input
        .lines()
        .enumerate()
        .map(|(y, l)| {
            l.chars()
                .enumerate()
                .map(|(x, c)| {
                    [match c {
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
                    }; 4]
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

    let (_, answer) = dijkstra(
        &(position, Direction::Right),
        |&(pos, dir): &(Coord, Direction)| {
            let mut suc = vec![((pos, dir.right()), 1000), ((pos, dir.left()), 1000)];
            if maze[pos.pos_neighbor(dir).unwrap()][dir] == Object::Space {
                suc.push(((pos.pos_neighbor(dir).unwrap(), dir), 1));
            }
            suc
        },
        |&(pos, _)| pos.x == end.1 && pos.y == end.0,
    )
    .unwrap();

    answer as isize
}

fn part2(_input: &str) -> isize {
    todo!()
}
