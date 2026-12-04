use crate::{SIZE, Sudoku};
use rand;

impl Sudoku {
    pub fn new() -> Sudoku {
        return Sudoku { content: [0; SIZE.pow(4) as usize], values: [1,2,3,4,5,6,7,8,9] };
    }
    pub fn random_generate () -> Sudoku {
        let mut new_sudoku: Sudoku = Sudoku::new();

        for j in 0..3  as usize{
            for i in 0..9 as usize {
                while !new_sudoku.validate_square(((i % 3 + 9*(i / 3)) + j*30) as i32) || new_sudoku.content[(i % 3 + 9*(i / 3)) + j*30] == 0 {
                    new_sudoku.content[(i % 3 + 9*(i / 3)) + j*30] = rand::random_range(1..10);
                }
            }
        }

        new_sudoku.fill_sudoku();

        return new_sudoku;
    }
    pub fn validate (&self) -> bool {
        for sqr in 0..self.content.len() {
            if !self.validate_square(sqr as i32) {
                return false;
            }
        }
        return true;
    }
    pub fn validate_square (&self, square: i32) -> bool { // this function is an ABOMINATION, but it works :)
        
        if self.content[square as usize] == 0 {return true;} // we dont validate empty squares, as they conflict with other empty squares

        for i in -(SIZE.pow(2))..(SIZE.pow(2)) as i32 { // validate line
            if i == 0 || square+i < 0 {continue;}

            if (square+i)/(SIZE*SIZE) == square/(SIZE*SIZE) { // check if the row is the same, if not continue.
                if self.content[(square+i) as usize] == self.content[square as usize] {
                    //println!("row: sq: {} i: {}", square, i);
                    return false;
                }
            }
        }
        for i in 0..(SIZE*SIZE) {   // validate column
            if i == square / (SIZE*SIZE) {continue;}
            if self.content[(square % (SIZE*SIZE) + i * (SIZE*SIZE)) as usize] == self.content[square as usize] {
                //println!("col: sq: {}, i: {}", square, i);
                return false;
            } 
        }
        // validate squat
        let squad = (square / SIZE % SIZE) + (square / SIZE.pow(3) % SIZE)* SIZE;
        for x in 0..SIZE {
            for y in 0..SIZE {
                if square != (((squad / SIZE) * SIZE.pow(3) + (squad % SIZE)*SIZE) + (y * SIZE.pow(2)) + x) && self.content[square as usize] == self.content[(((squad / SIZE) * SIZE.pow(3) + (squad % SIZE)*SIZE) + (y * 9) + x) as usize] {
                    //println!("sqd: {} sqr: {} x: {}, y: {}, read: {}",squad, square, x, y,self.content[square as usize] == self.content[(((squad / SIZE) * SIZE.pow(3) + (squad % SIZE)*SIZE) + (y * 9) + x) as usize]);
                    return false;
                }
            }
        }
        return true;
    }

    pub fn get_possible_square_values (&self, square: i32) -> Vec<i8> {
        let mut testing_sudoku = self.clone();
        let mut possible_values: Vec<i8> = vec![];

        for i in 1..10 {
            testing_sudoku.content[square as usize] = i;
            if testing_sudoku.validate_square(square) {
                possible_values.push(i);
            }
        }

        return possible_values;
    }

    pub fn fill_sudoku (&mut self) -> bool {
        let mut traceback: Vec<[usize; 2]> = vec![];
        let mut blacklist: [Vec<i8>; 81] = std::array::from_fn(|_| Vec::new());
//        for _ in 0..self.content.len() {
        while self.content.contains(&(0 as i8)) {
            let mut all_possible_square_values: Vec<Vec<i8>> = vec![];
            let mut lowest_possibility_square: usize = 10;
            let mut lowest_possibility_square_n: usize = 10;
            
            for square in 0..self.content.len() as i32 {
                let mut to_push = self.get_possible_square_values(square);
                let old_push = to_push.clone();
                for wrong_value in blacklist[square as usize].clone() {
                    to_push.retain(|value| *value != wrong_value);
                }
                if old_push != to_push {print!("removed smth on square {}: ", square); for i in old_push.clone() {print!(" {}", i);}print!(" -> "); for i in to_push.clone(){print!(" {}", i);} print!("\n"); print!("it's blacklist contains: "); for i in blacklist[square as usize].clone() {print!(" {}", i);} print!("\n");;}
                all_possible_square_values.push(to_push);
            }

            for square in 0..self.content.len() {
                if self.content[square] != 0 {continue;}
            
                if all_possible_square_values[square].len() < lowest_possibility_square_n {lowest_possibility_square = square; lowest_possibility_square_n = all_possible_square_values[square].len()}
            }
            
            //println!("square {} has least possible values: {}", lowest_possibility_square, all_possible_square_values[lowest_possibility_square].len());

            if all_possible_square_values[lowest_possibility_square].len() == 0 {
                println!("STUCK! unstucking...");
                self.unstuck(&mut traceback, &mut blacklist);
            } else /*if all_possible_square_values[lowest_possibility_square].len() == 1 */ {
                traceback.push([lowest_possibility_square, all_possible_square_values[lowest_possibility_square].len()]);
                self.content[lowest_possibility_square] = all_possible_square_values[lowest_possibility_square][0];
            }
        }

        return true;
    }

    pub fn unstuck (&mut self, traceback: &mut Vec<[usize; 2]>, blacklist: &mut [Vec<i8>; 81]) {
            for i in traceback.clone() {
                print!("{}", i[1])
            } print!("\n");
        while traceback[traceback.len()-1][1] == 1 {
            traceback.remove(traceback.len()-1);
            self.content[traceback[traceback.len()-1][0]] = 0;
        }

        blacklist[traceback[traceback.len()-1][0]].push(self.content[traceback[traceback.len()-1][0]]);
        self.content[traceback[traceback.len()-1][0]] = 0;
        traceback.remove(traceback.len()-1);
            for i in traceback.clone() {
                print!("{}", i[1])
            } print!("\n");
    }
}
