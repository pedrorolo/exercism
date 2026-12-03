pub fn annotate(garden: &[&str]) -> Vec<String> {
    let has_flower = |y: isize, x: isize| -> bool {
        if x < 0
            || y < 0
            || garden.len() == 0
            || y as usize >= garden.len()
            || x as usize >= garden[y as usize].len()
        {
            false
        } else {
            garden[y as usize].as_bytes()[x as usize] == b'*'
        }
    };

    let neighbors: [(isize, isize); 8] = [
        (-1, -1), (-1, 0), (-1, 1),
        (0, -1),           (0, 1),
        (1, -1),  (1, 0),  (1, 1),
    ];

    let count_adjacent_flowers = |y: isize, x: isize| {
        neighbors
            .iter()
            .filter(|&&(dy, dx)| has_flower(y + dy, x + dx))
            .count()
    };

    (0..garden.len())
        .map(|row| {
            (0..garden[row].len())
                .map(|column| {
                    let (y, x) = (row as isize, column as isize);
                    if has_flower(y, x) {
                        '*'
                    } else {
                        match count_adjacent_flowers(y, x) {
                            0 => ' ',
                            n => char::from(b'0' + n as u8),
                        }
                    }
                })
                .collect::<String>()
        })
        .collect()
}
