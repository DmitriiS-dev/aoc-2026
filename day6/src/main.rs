use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, BufRead};
use std::fmt;
use std::ops::Sub;


#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Coordinate {
    x: i32,
    y: i32
}

impl Sub for Coordinate{
    type Output= Coordinate;

    fn sub(self, other: Coordinate) -> Coordinate{
        Coordinate {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    } 
} 

impl fmt::Display for Coordinate{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result{
        write!(f, "({} {})", self.x, self.y)
    }
    
}


fn read_file_input(file_path: &str) -> HashMap<u32, HashSet<u32>>{
    let mut wires: HashMap<u32, HashSet<u32>> = HashMap::new();

    let file = File::open(file_path).expect("Error opening file");
    let reader = BufReader::new(file);

    for line in reader.lines(){
        let line = line.expect("Error reading line");

        let (id, connections) = line.split_once('-').unwrap();

        let id: u32= id.parse().unwrap();

        for connection in connections.split(','){
            let connection: u32 = connection.parse().unwrap();

            wires.entry(id).or_default().insert(connection);
            wires.entry(connection).or_default().insert(id);
        }

    }

    wires

}


fn part_1(graph: &HashMap<u32, HashSet<u32>>) -> (u32, Vec<Vec<u32>>) {

    let mut grid: Vec<Vec<u32>> = Vec::new();
    // populate grid with empty values (square grid so sqrt)
    for _ in 0..graph.len().isqrt(){
        let mut row: Vec<u32> = Vec::new();

        for _ in 0..graph.len().isqrt(){
            row.push(0);
        }
        grid.push(row);
    }

    //populate corners:
    let mut corners_id: Vec<u32> = Vec::new();
    for (&id, connections) in graph {
        if connections.len() == 2 {
            corners_id.push(id);
        }
    }
    corners_id.sort();
    let starting_id = corners_id[0];

    // walk over top row:
    grid[0][0] = starting_id;
    let mut neighbours = graph.get(&starting_id).unwrap().iter().copied();
    let p1_start = neighbours.next().unwrap();
    let p2_start = neighbours.next().unwrap();


    let mut prev = starting_id;
    let mut p1 = p1_start;
    let mut i = 1;

    // populate row:
    while !corners_id.contains(&p1){
        grid[0][i] = p1;
        let next = graph.get(&p1).unwrap().iter().copied()
            .find(|&x| x != prev && graph.get(&x).unwrap().len() < 4);
        prev = p1;
        p1 = next.unwrap();
        i +=1;
    }
    grid[0][i] = p1; //end corner

    // populate grid:
    let mut prev = starting_id;
    let mut p2 = p2_start;
    let mut i = 1;

    // populate col:
    while !corners_id.contains(&p2) {
        grid[i][0] = p2;
        let next = graph.get(&p2).unwrap().iter().copied()
            .find(|&x| x != prev && graph.get(&x).unwrap().len() < 4);
        prev = p2;
        p2 = next.unwrap();
        i += 1;
    }
    grid[i][0] = p2; // end corner


    // populate remaining grid:
    for r in 1..grid.len() {
        for c in 1..grid[0].len() {
            let above = graph.get(&grid[r - 1][c]).unwrap();
            let left = graph.get(&grid[r][c - 1]).unwrap();
            let diagonal = grid[r - 1][c - 1];

            let id = above.intersection(left).copied()
                .find(|&x| x != diagonal).unwrap();

            grid[r][c] = id;
        }
    }


    for row in &grid{
        println!("{:?}", row);
    }
    
    return (grid[grid.len()/2][grid[0].len()/2], grid);
    
}


fn part2(grid: Vec<Vec<u32>>) -> Coordinate {

    let mut l1: Option<Coordinate> = None;
    let mut l2: Option<Coordinate> = None;
    let mut l3: Option<Coordinate> = None;
    let mut l2026: Option<Coordinate> = None;


    for row in 0..grid.len(){
        for col in 0..grid[0].len(){
            let id = grid[row][col];
            let coord = Coordinate { x: col as i32, y: row as i32 };
            match id {
                1    => l1 = Some(coord),
                2    => l2 = Some(coord),
                3    => l3 = Some(coord),
                2026 => l2026 = Some(coord),
                _    => {}
            }
        }
    }
    let l1 = l1.expect("1 not found");
    let l2 = l2.expect("2 not found");
    let l3 = l3.expect("3 not found");
    let l2026 = l2026.expect("2026 not found");

    let mut l2_offset = l2 - l1;
    let mut l3_offset = l3 - l1;
    let mut l2026_offset = l2026 - l1;

    let mut new_l1 = Coordinate{x: 47, y: 30};
    let mut want_l2 = Coordinate{x: 29, y: 59};
    let mut want_l3 = Coordinate{x: 56, y: 35};


    let transformations: [fn(Coordinate) -> Coordinate; 8] = [
        |Coordinate { x, y }| Coordinate { x,      y       },
        |Coordinate { x, y }| Coordinate { x: -x,  y       },
        |Coordinate { x, y }| Coordinate { x,      y: -y   },
        |Coordinate { x, y }| Coordinate { x: -x,  y: -y   },
        |Coordinate { x, y }| Coordinate { x: y,   y: x    },
        |Coordinate { x, y }| Coordinate { x: -y,  y: x    },
        |Coordinate { x, y }| Coordinate { x: y,   y: -x   },
        |Coordinate { x, y }| Coordinate { x: -y,  y: -x   },
    ];

    let want_l2_offset = want_l2 - new_l1;
    let want_l3_offset = want_l3 - new_l1;

    for t in transformations{
        if t(l2_offset) == want_l2_offset && t(l3_offset) == want_l3_offset{
            let moved = t(l2026_offset);
            return Coordinate { x: new_l1.x+moved.x, y: new_l1.y+moved.y }
        }
    }    

    panic!("no transformation found!");


}



fn main() {

    let mut wires = read_file_input("puzzle.txt");

    
    let (answer, grid) = part_1(&wires);

    println!("{}", answer);

    println!("{}", part2(grid));
}
