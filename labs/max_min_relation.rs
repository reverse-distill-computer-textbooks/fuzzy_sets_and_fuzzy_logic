type Matrix = [[u8; 3]; 2];

fn compose(matrix: &Matrix, x: [u8; 3]) -> [u8; 2] {
    matrix.map(|row| row.into_iter().zip(x).map(|(a, u)| a.min(u)).max().unwrap())
}

fn greatest(matrix: &Matrix, b: [u8; 2]) -> Option<[u8; 3]> {
    let upper = std::array::from_fn(|j| {
        (0..2).map(|i| if matrix[i][j] > b[i] { b[i] } else { 2 }).min().unwrap()
    });
    (compose(matrix, upper) == b).then_some(upper)
}

fn digits<const N: usize>(mut n: usize) -> [u8; N] {
    std::array::from_fn(|_| {
        let d = (n % 3) as u8;
        n /= 3;
        d
    })
}

fn check() -> usize {
    let mut count = 0;
    for code in 0..729 {
        let [a, b, c, d, e, f] = digits::<6>(code);
        let matrix = [[a, b, c], [d, e, f]];
        for target in 0..9 {
            let b = digits::<2>(target);
            let mut solutions = Vec::new();
            for state in 0..27 {
                let x = digits::<3>(state);
                let ok = matrix.iter().zip(b).all(|(row, v)| {
                    (1..=2).all(|t| row.iter().zip(x).any(|(&a, u)| a >= t && u >= t) == (v >= t))
                });
                if ok {
                    solutions.push(x);
                }
            }
            match greatest(&matrix, b) {
                None => assert!(solutions.is_empty()),
                Some(got) => {
                    assert!(solutions.contains(&got));
                    assert!(solutions.iter().all(|x| x.iter().zip(got).all(|(&u, v)| u <= v)));
                }
            }
            count += 1;
        }
    }
    count
}

fn main() {
    println!("Verified {} systems", check());
    let [a, b, c] = greatest(&[[2, 1, 0], [0, 2, 1]], [1, 2]).unwrap();
    println!("Greatest solution (half-units): {a} {b} {c}");
    assert_eq!(greatest(&[[1, 1, 0], [0, 2, 1]], [2, 1]), None);
    println!("Impossible system: no solution");
}
