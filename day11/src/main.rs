use::std::fs::File;
use::std::io::{BufRead, BufReader};
use std::collections::HashMap;


#[derive(Debug, PartialEq, Copy, Clone)]
enum RuleType{
    AccAdd,
    AccSub,
    IfAccLess,
    IfAccGreater
}

#[derive(Debug, Eq, Hash, PartialEq)]
struct Bounds{
    upper: i64,
    lower: i64,
    count: i64
}

#[derive(Debug, PartialEq)]
struct Rule {
    Rtype: RuleType,
    X: i64,
    condition: Option<char>, // > or < or None
    Y: Option<i64>,
    invert_acc: bool,
}

fn read_file_input_helper(assembly_command: String) -> (i64, RuleType) {
    if assembly_command.contains("acc +") {
        let x_str = assembly_command.split_once("acc + ").unwrap().1;
        let x: i64 = x_str.parse().unwrap();
        return (x, RuleType::AccAdd);
    }
    else if assembly_command.contains("- acc") {
        let x_str = assembly_command.split_once(" - acc").unwrap().0;
        let x: i64 = x_str.parse().unwrap();
        return (x, RuleType::AccSub);
    }
    panic!("Invalid assembly command");
}
fn read_file_input(file_path: &str) -> Vec<Rule> {
    let file = File::open(file_path).expect("Failed to open file");
    let reader = BufReader::new(file);
    let mut lines: Vec<Rule> = Vec::new();

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        let (_, assembly_command) = line.split_once("acc = ").unwrap();

        // assembly command can be either:

        // ... if acc < Y or ... if acc > Y
        if assembly_command.contains("if") {
            let (condition, condition_type, separator) = if assembly_command.contains("<") {
                ('<', RuleType::IfAccLess, " if acc < ")
            } else if assembly_command.contains(">") {
                ('>', RuleType::IfAccGreater, " if acc > ")
            } else {
                panic!("Invalid condition in assembly command");
            };

            let (acc_x, y_str) = assembly_command.split_once(separator).unwrap();
            let (x, rule_type) = read_file_input_helper(acc_x.to_string());
            let y: i64 = y_str.trim().parse().unwrap();

            // The condition goes first: if it is false, skip the next rule
            lines.push(Rule {
                Rtype: condition_type,
                X: x,
                condition: Some(condition),
                Y: Some(y),
                invert_acc: rule_type == RuleType::AccSub
            });
        }
        // acc + X or X - acc
        else {
            let (x, rule_type) = read_file_input_helper(assembly_command.to_string());
            lines.push(Rule {
                Rtype: rule_type,
                X: x,
                condition: None,
                Y: None,
                invert_acc: rule_type == RuleType::AccSub
            });
        }
    }

    lines
}

fn part1(rules: &Vec<Rule>) -> i64 {
    let mut acc = 2026;

    for rule in rules {
        match rule.Rtype {
            RuleType::IfAccLess => {
                if acc < rule.Y.unwrap() {
                    if rule.invert_acc {
                        acc = rule.X - acc;
                    } else {
                        acc += rule.X;
                    }
                }
            }
            RuleType::IfAccGreater => {
                if acc > rule.Y.unwrap() {
                    if rule.invert_acc {
                        acc = rule.X - acc;
                    } else {
                        acc += rule.X;
                    }
                }
            }
            RuleType::AccAdd => {
                acc += rule.X;
            }
            RuleType::AccSub => {
                acc = rule.X - acc;
            }
        }
    }
    acc
}


fn apply_rule(lowerB: i64, higherB: i64, rule: &Rule, c: i64) -> Bounds {
    if rule.invert_acc {
        // X - acc: the ends swap over
        Bounds { lower: rule.X - higherB, upper: rule.X - lowerB, count: c }
    } else {
        // acc + X: both ends shift
        Bounds { lower: lowerB + rule.X, upper: higherB + rule.X, count: c }
    }
}


fn part2(rules: &Vec<Rule>) -> i64 {
    let mut bounds: Vec<Bounds> = Vec::new();

    //starting with a super large and super small bound (but within the i64 range)
    let mut upper_bound: i64 = 100_000_000_000_000_000;
    let mut lower_bound: i64 = -100_000_000_000_000_000;
    let range = Bounds{
        upper: upper_bound,
        lower: lower_bound,
        count: 1
    };
    bounds.push(range);

    // get the upper and lower bound
    for rule in rules{
        let mut new_bounds: Vec<Bounds> = Vec::new();
        for range in &bounds {
            let low = range.lower;
            let high = range.upper;
            let c = range.count;
        
            match rule.Rtype {
                    RuleType::IfAccLess => {
                        let y = rule.Y.unwrap();
                        if high < y {
                            // whole range passes
                            new_bounds.push(apply_rule(low, high, rule, c));
                        } else if low >= y {
                            // whole range fails: keep it unchanged
                            new_bounds.push(Bounds { lower: low, upper: high, count: c });
                        } else {
                            // the cut is inside the range: split it
                            new_bounds.push(apply_rule(low, y - 1, rule, c));
                            new_bounds.push(Bounds { lower: y, upper: high, count: c });
                        }
                    }
                    RuleType::IfAccGreater => {
                        let y = rule.Y.unwrap();
                        if low > y {
                            new_bounds.push(apply_rule(low, high, rule, c));
                        } else if high <= y {
                            new_bounds.push(Bounds { lower: low, upper: high, count: c });
                        } else {
                            new_bounds.push(Bounds { lower: low, upper: y, count: c });
                            new_bounds.push(apply_rule(y + 1, high, rule, c));
                        }
                    }
                    RuleType::AccAdd | RuleType::AccSub => {
                        new_bounds.push(apply_rule(low, high, rule, c));
                    }
                }
        }
        let mut seen: HashMap<(i64, i64), i64> = HashMap::new();
        for range in new_bounds{
            *seen.entry((range.lower, range.upper)).or_insert(0) += range.count;
            
        }
        bounds = seen.into_iter().map(|((lower, upper), count)| Bounds {lower, upper, count}).collect();
    }

    let mut count = 0;
    for bound in &bounds{
        let (upper, lower) = (bound.upper, bound.lower);
        if 2026 <= bound.upper && 2026 >= bound.lower{
            count += bound.count;
        } 

    }

    count as i64

}

fn main() {
    let rules = read_file_input("puzzle.txt");
    println!("Parsed {} rules", rules.len());

    let ans = part1(&rules);
    println!("{}", ans);
    
    let ans2 = part2(&rules);
    println!("{}", ans2);
}

#[cfg(test)]
mod tests;
