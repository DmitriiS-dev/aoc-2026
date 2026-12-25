use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug)]
struct FromCoord{
    id: String,
    coord: Coord
}

#[derive(Debug)]
struct BetweenCoord{
    varX: String,
    varY: String,
}

#[derive(Debug, Clone, Copy)]
struct Coord {
    x: i32,
    y: i32
}


enum Point{
    Known(Coord),
    From(FromCoord),
    Between(BetweenCoord),
}

fn read_file_input(file_path: &str) -> (HashMap<String, Coord>, HashMap<String, FromCoord>, HashMap<String, BetweenCoord>, Vec<(String, Point)>){
    let mut known: HashMap<String, Coord> = HashMap::new();
    let mut from_unknowns: HashMap<String, FromCoord> = HashMap::new();
    let mut between_unknowns: HashMap<String, BetweenCoord> = HashMap::new();

    let file = File::open(file_path).expect("Error opening file");
    let reader = BufReader::new(file);

    let mut rules: Vec<(String, Point)> = Vec::new();

    for line in reader.lines(){
        let line = line.expect("Error reading line");

        //known: ("A is at 10606,13707")
        if line.contains("is at"){
            let (id, coords) = line.split_once(" is at ").unwrap();
            let (x, y) = coords.split_once(',').expect("coords missing comma");
            let coords = Coord{
                x: x.trim().parse().expect("x is not a number"),
                y: y.trim().parse().expect("y is not a number")
            };
            known.insert(id.to_string(), coords);
            rules.push((id.to_string(), Point::Known(coords)));


        }
        // ("B is +17,-161 from A")
        else if line.contains("from"){
            let (id, rest) = line.split_once(" is ").unwrap();
            let (coords, from_id) = rest.split_once(" from ").unwrap();
            let (x, y) = coords.split_once(",").expect("coords missing comma");

            let offset = Coord {
                x: x.trim().parse().expect("x is not a number"),
                y: y.trim().parse().expect("y is not a number")
            };
            
            from_unknowns.insert(
                id.to_string(),
                FromCoord {id: from_id.trim().to_string(), coord: offset},
            );
            rules.push((id.to_string(), Point::From(FromCoord {id: from_id.trim().to_string(), coord: offset})));

        }
        // ("D is between E and B")
        else if line.contains("between"){
            let (id, between_ids) = line.split_once(" is between ").unwrap();
            let (varX, varY) = between_ids.split_once(" and ").unwrap();

            between_unknowns.insert(
                id.to_string(),
                BetweenCoord {
                    varX: varX.to_string(),
                    varY: varY.to_string(),

                }
            );
            rules.push((id.to_string(), Point::Between(BetweenCoord {
                varX: varX.to_string(),
                varY: varY.to_string(),
            })));
        }
    }

    (known, from_unknowns, between_unknowns, rules)

}


fn resolve(id: &str, global_map: &mut HashMap<String, Point>) -> Coord{
    let coord = match &global_map[id]{
        Point::Known(coord) => *coord,

        Point::From(coord) => {
            let (ref_id, offset) = (coord.id.clone(), coord.coord);
            let base = resolve(&ref_id, global_map);
            Coord {x: base.x + offset.x, y: base.y + offset.y}
        }

        Point::Between(coord) => {
            let (a_id, b_id) = (coord.varX.clone(), coord.varY.clone());
            let a = resolve(&a_id, global_map);
            let b = resolve(&b_id, global_map);
            Coord {x: (a.x+b.x) / 2, y: (a.y+b.y) / 2}
        }
    };
    global_map.insert(id.to_string(), Point::Known(coord));
    
    coord
}


fn part1(known: HashMap<String, Coord>, from_unknowns: HashMap<String, FromCoord>, between_unknowns:  HashMap<String, BetweenCoord>) -> (i32, i32){

    let mut global_map: HashMap<String, Point> = HashMap::new();

    for (id, c) in known {
        global_map.insert(id, Point::Known(c));
    }
    for (id, f) in from_unknowns {
        global_map.insert(id, Point::From(f));
    }
    for (id, b) in between_unknowns {
        global_map.insert(id, Point::Between(b));
    }
    
    let shovel = resolve("SHOVEL", &mut global_map);
    (shovel.x, shovel.y)

}


fn add_point(cols: &mut HashMap<String, usize>, name: &str){
    let next = cols.len();
    cols.entry(name.to_string()).or_insert(next);
}


fn part2(rules: Vec<(String, Point)>) -> (i32, i32){

    let mut cols: HashMap<String, usize> = HashMap::new();

    for (id, point) in &rules{
        add_point(&mut cols, id);

        if let Point::From(f) = point{
            add_point(&mut cols, &f.id);
        }
        else if let Point::Between(b) = point{
            add_point(&mut cols, &b.varX);
            add_point(&mut cols, &b.varY);
        }
    }

     let n = cols.len();
    let x_col = cols["X"];

    // turn every rule into a row, last two numbers are x and y
    let mut rows: Vec<Vec<f64>> = Vec::new();

    for (id, point) in &rules{
        let mut row = vec![0.0; n + 2];

        match point{
            // A = 10,20
            Point::Known(c) => {
                row[cols[id]] = 1.0;
                row[n] = c.x as f64;
                row[n + 1] = c.y as f64;
            }
            // B - A = 17,-161
            Point::From(f) => {
                row[cols[id]] = 1.0;
                row[cols[&f.id]] = -1.0;
                row[n] = f.coord.x as f64;
                row[n + 1] = f.coord.y as f64;
            }
            // 2D - E - C = 0,0
            Point::Between(b) => {
                row[cols[id]] = 2.0;
                row[cols[&b.varX]] = -1.0;
                row[cols[&b.varY]] = -1.0;
            }
        }
        rows.push(row);
    }

    // clear every column except X
    let mut used = 0;

    for col in 0..n{
        if col == x_col{
            continue;
        }

        // find the unused row with the biggest number in this column
        let mut best = used;
        for i in used..rows.len(){
            if rows[i][col].abs() > rows[best][col].abs(){
                best = i;
            }
        }

        // no unused rows left, or this column is already all zeros
        if best >= rows.len() || rows[best][col].abs() < 1e-9{
            continue;
        }

        rows.swap(used, best);
        let pivot = rows[used].clone();
        used += 1;

        // subtract it from the rows below so this column becomes 0
        for i in used..rows.len(){
            let factor = rows[i][col] / pivot[col];
            if factor == 0.0{
                continue;
            }
            for j in 0..n + 2{
                rows[i][j] -= factor * pivot[j];
            }
        }
    }

    // the rows left over only have X in them
    for i in used..rows.len(){
        let x_count = rows[i][x_col];
        if x_count.abs() > 1e-9{
            let x = rows[i][n] / x_count;
            let y = rows[i][n + 1] / x_count;
            return (x.round() as i32, y.round() as i32);
        }
    }

    panic!("X can't be worked out from these rules!");


}


fn main() {

    let (known, from_unknowns, between_unknowns, rules) = read_file_input("puzzle.txt");

    let answer = part1(known, from_unknowns, between_unknowns);

    println!("{:?}", answer);

    println!("{:?}", part2(rules));

    // println!("{:#?}", known);
    // println!("{:#?}", from_unknowns);
    // println!("{:#?}", between_unknowns);

}


