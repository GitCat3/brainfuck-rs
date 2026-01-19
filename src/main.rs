use std::env;
use std::fs;
use std::io;


fn handleforwardloop(contents: &[u8], programspace: &[u8; 30000], location: usize, datapointer: usize) -> usize {
    if programspace[datapointer] != 0 {
        return location+1;
    }
    else {
        let mut seconditerator = location;
        let mut depth = 1;
        while depth > 0 {
            seconditerator += 1;
            if contents[seconditerator] == b'[' {
                depth += 1;
            }
            else if contents[seconditerator] == b']' {
                depth -= 1;
            }
        }
        return seconditerator+1;
    }
}

fn handlebackwardloop(contents: &[u8], programspace: &[u8; 30000], location: usize, datapointer: usize) -> usize {
    if programspace[datapointer] == 0 {
        return location+1;
    }
    else {
        let mut seconditerator = location;
        let mut depth = 1;
        while depth > 0 {
            seconditerator -= 1;
            if contents[seconditerator] == b']' {
                depth += 1;
            }
            else if contents[seconditerator] == b'[' {
                depth -= 1;
            }
        }
        return seconditerator;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let filename = &args[1];

    // Initialize BrainFuck programming space
    let mut programspace: [u8; 30000] = [0; 30000];
    let mut datapointer = 0;
    
    println!("running interpreter on {}", filename);

    let binding = fs::read_to_string(filename).expect("Should have been able to read the file, file may not exist");
    let contents = binding.as_bytes();

    let mut chariterator = 0;

    while chariterator <= contents.len()-1 {
        if contents[chariterator] == b'>' {
            if datapointer == programspace.len() {
                continue;
            }
            datapointer += 1;
        }
        else if contents[chariterator] == b'<' {
            if datapointer == 0 {
                continue;
            }
            datapointer -= 1;
        }
        else if contents[chariterator] == b'+' {
            programspace[datapointer] += 1;
        }
        else if contents[chariterator] == b'-' {
            programspace[datapointer] -= 1;
        }
        else if contents[chariterator] == b'.' {
            println!("{}", programspace[datapointer]);
        }
        else if contents[chariterator] == b',' {
            let mut buffer = String::new();
            let stdin = io::stdin();
            stdin.read_line(&mut buffer).expect("couldn't read user input");
            let inputbyte: u8 = buffer.trim().as_bytes()[0];
            programspace[datapointer] = inputbyte;
        }
        else if contents[chariterator] == b'[' {
            chariterator = handleforwardloop(contents, &programspace, chariterator, datapointer);
            continue;
        }
        else if contents[chariterator] == b']' {
            chariterator = handlebackwardloop(contents, &programspace, chariterator, datapointer);
            continue;
        }


        else {
            continue;
        }

        chariterator += 1;
    }
}
