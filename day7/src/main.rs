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


fn part2(rules: Vec<(String, Point)>) -> (i32, i32){

    let mut map: HashMap<String, Coord> = HashMap::new();

    while map.get("X").is_none(){
        let map_length = map.len();

        for (id, point) in &rules{
            if let Point::Known(c) = point{
                map.insert(id.clone(), c.clone());
            }
            else if let Point::From(f) = point{
                // id = B
                // f = (inner_id, coord)
                // ("B is +17,-161 from A")
                let (inner_id, offset) = (f.id.clone(), f.coord);
                // B is none;
                if map.get(id).is_none(){
                    // A is none:
                    if map.get(&inner_id).is_none(){
                        continue;                         
                    }
                    // A is not none:
                    else{
                        let inner_coord = map.get(&inner_id).unwrap();
                        map.insert(id.clone(), Coord{
                            x: inner_coord.x + offset.x,
                            y: inner_coord.y + offset.y
                        });
                    }     
                }
                // B is not None:
                else{
                    // A is None:
                    let b_coords = map.get(id).unwrap();
                    map.insert(inner_id, Coord{
                        x: b_coords.x - offset.x,
                        y: b_coords.y - offset.y

                    });                    
                }            
                
            }
            else if let Point::Between(b) = point{
                // ("D is between E and C")
                let (e, c) = (b.varX.clone(), b.varY.clone());
                // D is unknown, E and C are known
                if map.get(id).is_none() && map.get(&e).is_some() && map.get(&c).is_some(){
                    let (e_coords, c_coords) = (map.get(&e).unwrap(), map.get(&c).unwrap());
                    map.insert(id.clone(), Coord {
                        x: (e_coords.x + c_coords.x) / 2,
                        y: (e_coords.y + c_coords.y) / 2
                    });
                }

                // D and E are known and C is unknown:
                else if map.get(id).is_some() && map.get(&e).is_some() && map.get(&c).is_none(){
                    let (d_coords, e_coords) = (map.get(id).unwrap(), map.get(&e).unwrap());
                    map.insert(c, Coord{
                        x: 2*d_coords.x - e_coords.x,
                        y: 2*d_coords.y - e_coords.y
                    });

                }

                // D and C are known and E is unknown:
                else if map.get(id).is_some() && map.get(&e).is_none() && map.get(&c).is_some(){
                    let (d_coords, c_coords) = (map.get(id).unwrap(), map.get(&c).unwrap());
                    map.insert(e, Coord{
                        x: 2*d_coords.x - c_coords.x,
                        y: 2*d_coords.y - c_coords.y
                    });
                }

                // D is unknown and either E or C are unknown:
                else{
                    continue;
                }

                
            }

        }

        if map_length == map.len(){
            panic!("Map size has not changed!");
        }

    }

    let X = map.get("X").unwrap();
    
    (X.x, X.y)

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


