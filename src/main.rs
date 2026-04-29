use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");
    let s = input.trim();
    
    let n = s.len();
    let bytes = s.as_bytes();
    let mut pi = vec![0; n];
    
    // Prefix function (KMP)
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
    
    // Find all borders
    let mut borders = Vec::new();
    let mut k = pi[n - 1];
    while k > 0 {
        borders.push(k);
        k = pi[k - 1];
    }
    borders.reverse();
    
    // Print output
    for (i, &len) in borders.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", len);
    }
    println!();
}
