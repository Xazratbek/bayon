//! Live typing: only the end of the text that changed is typed again.

/// How many characters to erase, and what to type then.
pub fn change<'a>(from: &str, to: &'a str) -> (usize, &'a str) {
    let same = from
        .chars()
        .zip(to.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum::<usize>();
    (from[same..].chars().count(), &to[same..])
}

#[cfg(test)]
mod tests {
    use super::change;

    #[test]
    fn only_the_end_changes() {
        assert_eq!(change("", "salom"), (0, "salom"));
        assert_eq!(change("salom dunyo", "salom dunyoga"), (0, "ga"));
        assert_eq!(change("шаҳар ва", "шаҳарда"), (3, "да"));
        assert_eq!(change("bir", "bir"), (0, ""));
        assert_eq!(change("bir ikki", "bir"), (5, ""));
    }
}
