fn test(func: fn(&str) -> isize, answer: isize, path: &str) {
    assert_eq!(
        func(&std::fs::read_to_string(path).expect("Unable to read file")),
        answer
    );
}

#[test]
fn test1() {
    test(super::part1, 7036, "sample1.txt");
    test(super::part1, 11048, "sample2.txt");
}

#[test]
fn test2() {
    const ANSWER2: isize = 0;
    let sample2 = std::fs::read_to_string("sample2.txt").expect("Unable to read file");
    assert_eq!(super::part2(&sample2), ANSWER2);
}
