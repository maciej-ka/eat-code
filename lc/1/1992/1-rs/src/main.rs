struct Solution;

type Grid = Vec<Vec<i32>>;

impl Solution {
    pub fn find_farmland(land: Grid) -> Grid {
        let mut result = vec![];
        let mut land = land;
        let rows = land.len();
        let cols = land[0].len();

        for i in 0..rows {
            for k in 0..cols {
                if land[i][k] == 1 {
                    result.push(Self::consume_farm(&mut land, i, k));
                }
            }
        }

        result
    }

    pub fn consume_farm(land: &mut Grid, row: usize, col: usize) -> Vec<i32> {
        let rows = land.len();
        let mut i = row;
        while i + 1 < rows && land[i + 1][col] == 1 {
            i += 1;
        }
        let size_rows = i - row;

        let cols = land[0].len();
        let mut k = col;
        while k + 1 < cols && land[row][k + 1] == 1 {
            k += 1;
        }
        let size_cols = k - col;

        for i in row..=row + size_rows {
            for k in col..=col + size_cols {
                land[i][k] = 0;
            }
        }

        vec![row as i32, col as i32, (row + size_rows) as i32, (col + size_cols) as i32]
    }
}

#[test]
fn test_1() {
    let actual = Solution::find_farmland(vec![vec![1, 0, 0], vec![0, 1, 1], vec![0, 1, 1]]);
    let expected = vec![vec![0, 0, 0, 0], vec![1, 1, 2, 2]];
    assert_eq!(actual, expected);
}

#[test]
fn test_2() {
    let actual = Solution::find_farmland(vec![vec![1, 1], vec![1, 1]]);
    let expected = vec![vec![0, 0, 1, 1]];
    assert_eq!(actual, expected);
}

#[test]
fn test_3() {
    let actual = Solution::find_farmland(vec![vec![0]]);
    let expected: Vec<Vec<i32>> = vec![];
    assert_eq!(actual, expected);
}

#[test]
fn test_4() {
    let actual = Solution::find_farmland(vec![vec![1, 1], vec![0, 0]]);
    let expected = vec![vec![0, 0, 0, 1]];
    assert_eq!(actual, expected);
}

