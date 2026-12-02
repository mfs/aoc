type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;

fn main() -> Result<()> {
    let _input = include_str!("../../input/empty.txt");

    Ok(())
}

fn _parse(_input: &str) {
    /* read input into String
    let mut buffer = String::new();
    io::stdin().lock().read_to_string(&mut buffer)?;
    */

    /* process stdin as lines
    for line in io::stdin().lock().lines() {
        println!("--- {}", line?);
    }
    */

    /* process stdin as chars (ascii only)
    for byte in io::stdin().lock().bytes() {
        println!("{}", byte? as char);
    }
    */

    /* process stdin as lines of space separated ints
    for line in io::stdin().lock().lines() {
        let x: Vec<u64> = line?
            .split(' ')
            .map(|x| x.parse())
            .collect::<Result<_, _>>()?;
        println!("{:?}", x);
    }
    */

    /* process stdin using split and regex
    use regex::Regex;
    let mut s = String::new();
    io::stdin().lock().read_to_string(&mut s)?;

    let re = Regex::new(r"([LR])(\d+)")?;

    for e in s.split(",") {
        if let Some(caps) = re.captures(e) {
            let r = &caps[1];
            let d: i64 = caps[2].parse()?;
        }
    }
    */
}

fn _part1() {

}

fn _part2() {

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() -> Result<()> {
        let _input = "\
TEST DATA";

        Ok(())
    }
}
