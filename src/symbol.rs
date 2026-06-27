//Go through file before hand and make symbol table

use std::collections::HashMap;
use std::fs::File;
use std::io::{
    self,
    BufRead,
    BufReader,
};


pub struct symbol_table {
    Table: HashMap<String, i32>,

}

impl symbol_table {
    pub fn new(file: &File) -> io::Result<self> {
        
        //Iterate through a reference to a file, keep track of valid lines
        
        let reader = BufReader::new(file);
        let line_count = 0;
        
        for line in reader.lines() {
            let line_content: String = line?;
            
            if line_content.find('(').is_none() 
                && (line_content.chars().next().unwrap() == '@' 
                    && line_content[1..].parse::<i32>().is_ok()) {

                    line_count += 1;
                    continue;
            }

            //Have a 


        } 

        Self {

        }
    }
    


}
