use std::fs::{
    File,
};

use std::collections::HashMap;

use std::string::String;

use std::io::{
    self,
    BufReader,
    BufRead,
    Seek,
    SeekFrom,
};

#[derive(PartialEq, Debug, Clone)]
pub enum InstrucType{
    AType,
    CType,
    LType,
    NoType,
}

pub struct Parse {
   reader: BufReader<File>,
   curr_instruc: String,
   curr_instruc_type: InstrucType,
   symbol_table: Option<HashMap<String, i32>>,
}

//f to find, then f / F to navigate finds
//# enter bar -> jump that many down
impl Parse {
    
    pub fn new(path: String) -> io::Result<Self> {
        let file = File::open(&path)?;
        let reader = BufReader::new(file);
        

        Ok(Self {
           reader: reader,
           curr_instruc: String::from(""),
           curr_instruc_type: InstrucType::NoType,
           //Dont init the smbol table yet
           symbol_table: None,
        })
    }

    pub fn has_more_lines(&mut self) -> bool {
       self.reader.fill_buf().unwrap().is_empty()
    }
   
    pub fn get_value_of_symbol(&self, symbol: &str) -> Option<String> {
        if self.symbol_table.as_ref().unwrap().contains_key(&(symbol.to_string())) {
            return Some(self.symbol_table.as_ref().unwrap().get(&(symbol.to_string()))?.to_string());
        }
        return None;

    }

    pub fn create_symbol_table(&mut self) -> io::Result<()> {
       
        let mut line_number = 0;
        
        //Pre set R0-R15 keys and other symbolic symbols
        let keys = vec![String::from("R0"), String::from("R1"),
            String::from("R2"), String::from("R3"),
            String::from("R4"), String::from("R5"),
            String::from("R6"), String::from("R7"),
            String::from("R8"), String::from("R9"),
            String::from("R10"), String::from("R11"),
            String::from("R12"), String::from("R13"),
            String::from("R14"), String::from("R15"),
            String::from("SP"), String::from("LCL"),
            String::from("ARG"), String::from("THIS"),
            String::from("THAT"), String::from("SCREEN"),
            String::from("KBD") ];
        //Pre defined registers/ screen and keyboard layouts in Hack ROM
        let vals = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 16384, 24576];

        let mut symbol_table: HashMap<String, i32> = keys.into_iter().zip(vals.into_iter()).collect();
        //Pre set R0-R15 as 0-15 in tqbgle
        //and add Sp, LCL, ard, this that
        
        let mut add_var = 16;
        

        //Pass one, gather JUST labels, and add to table with line enumber
        while self.advance()? == true {
            if self.curr_instruc_type == InstrucType::LType {
                //Label type, put in table at the correct line number
                let label = self.curr_instruc.replace("(", "").replace(")", "");
                symbol_table.insert(label, line_number);
            } else {
                line_number += 1; 
            }
        }

        self.reader.seek(SeekFrom::Start(0))?;

        while self.advance()? == true {
            //Now replace all variables / symbols with their number.
            //If unseen yet, add variable to table
            if self.curr_instruc_type == InstrucType::AType {
                //Only need to add in unseen A variables
                if self.curr_instruc[1..].parse::<i32>().is_ok(){
                    continue;
                }
                //Was an address dont need to worry about
                
                //Only need to up add_var if adding a new one
                if symbol_table.contains_key(&self.curr_instruc[1..]) {
                    //If already have, then skip
                    continue
                }

                //Dont have yet, now add
                symbol_table.entry(self.curr_instruc[1..].to_string()).or_insert(add_var);
                add_var += 1; 
            }
        } 

        self.symbol_table = Some(symbol_table);
        self.reader.seek(SeekFrom::Start(0))?;
        Ok(())
    }

    pub fn advance(&mut self) -> io::Result<bool> {
        if self.has_more_lines() {
           return Ok(false); 
        }

        let mut buf = String::new();
        
        loop {
            buf.clear();
            let bytes = self.reader.read_line(&mut buf)?;
            if bytes == 0 {
                //EOF, get outta here
                return Ok(false);
            }
            let line = buf.trim();
            if line.is_empty() {
                continue;
            }
            if line.starts_with("//"){
                continue;
            }
            self.curr_instruc = line.to_string();
            if let Some('@') = self.curr_instruc.chars().next() {
                self.curr_instruc_type = InstrucType::AType;
                break;
            }
            if self.curr_instruc.contains('=') || self.curr_instruc.contains(';') {
                self.curr_instruc_type = InstrucType::CType; 
                break;
            }
            if !self.curr_instruc.is_empty() {
                self.curr_instruc_type = InstrucType::LType;
            }
            break;
        }

        Ok(true)
    }

    pub fn instruction_type(&self) -> Option<InstrucType> {
        return Some(self.curr_instruc_type.clone());
    }

    pub fn symbol(&self) -> Option<String> {
        match self.curr_instruc_type {
            InstrucType::AType => {
                return Some(self.curr_instruc[1..].to_string());
            },
            InstrucType::LType => {
                return Some(self.curr_instruc[1..self.curr_instruc.len()-1].to_string());
            },
            _ => {
                return None
            }
        }

    }

    pub fn dest(&self) -> Option<String> {
        if self.curr_instruc_type == InstrucType::CType {
            //Return positions 10, 11, 12
            //If there is something before the equal sign
            if let Some(bytes_to_equal) = self.curr_instruc.find("=") {
                let dest = self.curr_instruc[0..bytes_to_equal].trim();
                return Some(dest.to_string());
            } else {
                return Some("null".to_string());
            }
            //If no =, then dest is ommitted
        }
        return None;
    }

    pub fn comp(&self) -> Option<String> {
       //Trim and return everything after =
       if self.curr_instruc_type != InstrucType::CType {
           return None;
       }
        
       if let Some(equality_pos) = self.curr_instruc.find("=") {
            return Some(self.curr_instruc[equality_pos+1..].to_string());
       }
       //If no =, then search for ;
        if let Some(semi_pos) = self.curr_instruc.find(";") {
            return Some(self.curr_instruc[0..semi_pos].to_string());
        } 

        return Some(self.curr_instruc.trim().to_string());

    }

    pub fn jump(&self) -> Option<String> {
       if self.curr_instruc_type != InstrucType::CType {
           return None;
       }
        
       if let Some(semi_pos) = self.curr_instruc.find(";") {
            return Some(self.curr_instruc[semi_pos+1..].to_string());
       } else {
           return Some("null".to_string());
       }

    }
    
    #[allow(dead_code)]
    pub fn print_metadata(&self) {
        //Print out everything relating to this current instruction
        println!("The current instruction is: {},
        The current instruction type is: {:?}, the symbol is: {:?},
        dest: {:?}, comp: {:?}, jump: {:?}
        ",
            self.curr_instruc, self.curr_instruc_type, self.symbol(), self.dest(), self.comp(), self.jump()
        );
    }


}







    







