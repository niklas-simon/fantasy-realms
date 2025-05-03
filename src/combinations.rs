fn rightmost_replaceable(x: &[i32], a: &[i32], n: usize, k: usize) -> Option<usize> {
    let mut j = k;
    while j >= 1 && x[j - 1] == a[n - k + j - 1] {
        j -= 1;
    }
    if j >= 1 {
        Some(j)
    } else {
        None
    }
}

pub fn combinations(initial: &[i32;7], max: usize) -> Vec<String> {
    let mut combins: Vec<String> = vec![];

    let n: usize = 52;
    let k: usize = 7;
    let mut x = initial.clone();
    let a = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51 ];
    let mut opt_j = rightmost_replaceable(&x, &a, n, k);
    while let Some(j) = opt_j {
        let i = a.iter().position(|a_i| *a_i == x[j - 1]).unwrap();
        for l in 0..k - j + 1 {
            x[j + l - 1] = a[i + l + 1];
        }
        combins.push(x.map(|i| i.to_string()).join(","));
        if combins.len() >= max {
            break;
        }
        opt_j = rightmost_replaceable(&x, &a, n, k);
    }
    combins
}