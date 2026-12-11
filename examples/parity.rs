// Extended Hamming (8,4); code positions in the explanation are one-based.
const DATA: [u8; 4] = [3, 5, 6, 7];

fn bit(word: u8, position: u8) -> u8 {
    (word >> (position - 1)) & 1
}

fn syndrome(word: u8) -> u8 {
    (1..=7).filter(|&i| bit(word, i) != 0).fold(0, |a, i| a ^ i)
}

fn encode(payload: u8) -> Option<u8> {
    if payload >= 16 {
        return None;
    }
    let mut word = 0;
    for (j, pos) in DATA.into_iter().enumerate() {
        word |= ((payload >> j) & 1) << (pos - 1);
    }
    let syn = syndrome(word);
    for pos in [1, 2, 4] {
        if syn & pos != 0 {
            word |= 1 << (pos - 1);
        }
    }
    Some(word | (((word.count_ones() & 1) as u8) << 7))
}

#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Clean(u8),
    Corrected(u8),
    Detected,
}

fn decode(mut word: u8) -> Outcome {
    let syn = syndrome(word);
    let odd = word.count_ones() & 1 != 0;
    if !odd && syn != 0 {
        return Outcome::Detected;
    }
    if odd {
        let pos = if syn == 0 { 8 } else { syn };
        word ^= 1 << (pos - 1);
    }
    let payload = DATA.into_iter().enumerate().map(|(j, pos)| bit(word,pos) << j).sum();
    if odd { Outcome::Corrected(payload) } else { Outcome::Clean(payload) }
}

fn main() {
    let word = encode(13).unwrap();
    println!("payload=13 codeword={word:08b}");
    for mask in [0, 1 << 4, (1 << 0) | (1 << 5)] {
        match decode(word ^ mask) {
            Outcome::Clean(p) => println!("clean {p}"),
            Outcome::Corrected(p) => println!("corrected {p}"),
            Outcome::Detected => println!("detected -"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_and_every_mask_of_weight_at_most_two() {
        let words: Vec<_> = (0..16).map(|p| encode(p).unwrap()).collect();
        let mut min = 8;
        for (p, &word) in words.iter().enumerate() {
            assert_eq!(decode(word), Outcome::Clean(p as u8));
            for &other in &words[p+1..] {
                min = min.min((word ^ other).count_ones());
            }
            for i in 0..8 {
                assert_eq!(decode(word ^ (1 << i)), Outcome::Corrected(p as u8));
                for j in i+1..8 {
                    assert_eq!(decode(word ^ (1 << i) ^ (1 << j)), Outcome::Detected);
                }
            }
        }
        assert_eq!(min, 4);
        assert_eq!(encode(16), None);
    }

    #[test]
    fn three_errors_escape_the_guarantee() {
        assert_eq!(decode(encode(0).unwrap() ^ 0b111), Outcome::Corrected(1));
    }
}
