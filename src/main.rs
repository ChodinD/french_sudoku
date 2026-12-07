mod generate;
use std::fs;
use std::io::{BufReader, BufRead};
const SIZE: i32 = 3; // okay, we dont implement a way to change this YET, this would be too much

#[derive(Debug, Clone, Copy)]
struct Sudoku {
    content: [i8; SIZE.pow(4) as usize]
}

fn main() {
    let main_sudoku = Sudoku::random_generate();
    // load vocabulary
        let vocab_file = fs::File::open("Vokabular.csv").unwrap();
        let reader = BufReader::new(vocab_file);

        let mut lines = Vec::new();

        for line in reader.lines() {
            lines.push(line.unwrap());
        }

        let vocabulary = lines
            .iter()
            .map(|line| line.split(',').collect())
            .collect();

    let main_sudoku_text = place_words(&main_sudoku, &vocabulary);

    for i in 0..9 {
        for j in 0..9 {
            print!("{},",main_sudoku.content[j+i*9]);
        }
        print!("\n");
    }

    for i in 0..9 {
        for j in 0..9 {
            print!("{},",main_sudoku_text[j+i*9]);
        }
        print!("\n");
    }

    write_to_file(&main_sudoku, &vocabulary);
}

fn write_to_file (sudoku: &Sudoku, vocabulary: &Vec<Vec<&str>>) {
    let format_from: [String; 81] = place_words(&sudoku, &vocabulary);
    let mut to_write: String = format_from[0].clone();

    for i in 1..81 {
        to_write = format!("{}{}{}", to_write,{if i % 9 == 0{"\n"} else {","}}, format_from[i]);
    }

    fs::write("out.csv", to_write).expect("");
}

fn place_words(sudoku: &Sudoku, vocabulary: &Vec<Vec<&str>>) -> [String; 81] {
    /*let _word_lookup_testing: [Vec<&str>; 9] = [
        vec!["eins", "one", "uno","une"],
        vec!["zwei", "two", "dos","deu"],
        vec!["drei", "three", "tres","troi"],
        vec!["vier", "four", "quatro","quatre"],
        vec!["fünf", "five", "thinco","cinq"],
        vec!["sechs", "six", "hexo","hexeur"],
        vec!["sieben", "seven", "septo","septeur"],
        vec!["acht", "eight", "octo","octeur"],
        vec!["neun", "nine", "nino","nineur"]
    ]; */
    let mut vocabulary_clone = vocabulary.clone();
    let mut word_lookup: [Vec<&str>; 9] = [vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]];

    for i in 0..9 {
        let chosen = rand::random_range(0..vocabulary_clone.len());
        word_lookup[i] = vocabulary_clone[chosen].clone();
        vocabulary_clone.remove(chosen);
    }

    let mut to_return: [String; 81] = std::array::from_fn(|_| String::new());

    for i in 0..81 as usize {
        let spot_val = sudoku.content[i].clone() as usize;
        let word_len = word_lookup[spot_val - 1].len();

        to_return[i] = word_lookup[spot_val - 1][i % word_len].to_string();
    }

    return to_return;
}
