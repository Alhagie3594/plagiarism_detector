#[test]
fn test_example() {
    let s = "abcababcab";
    let result = find_borders(s);
    assert_eq!(result, vec![2, 5]);
}

#[test]
fn test_no_borders() {
    let s = "abcde";
    let result = find_borders(s);
    assert_eq!(result.len(), 0);
}

#[test]
fn test_all_same() {
    let s = "aaaaa";
    let result = find_borders(s);
    assert_eq!(result, vec![1, 2, 3, 4]);
}

fn find_borders(s: &str) -> Vec<usize> {
    let n = s.len();
    let bytes = s.as_bytes();
    let mut pi = vec![0; n];
    
    for i in 1..n {
        let mut j = pi[i - 1];
        while j > 0 && bytes[i] != bytes[j] {
            j = pi[j - 1];
        }
        if bytes[i] == bytes[j] {
            j += 1;
        }
        pi[i] = j;
    }
    
    let mut borders = Vec::new();
    let mut k = pi[n - 1];
    while k > 0 {
        borders.push(k);
        k = pi[k - 1];
    }
    borders.reverse();
    borders
}
