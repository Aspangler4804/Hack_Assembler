///  Main Assembler Loop for Hack Aseembly code
///

mod code;
mod parse; 
use std::{
    env,
    path::Path,
    fs::OpenOptions,
    io::{
        self,
        Write,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>>  {

    //Get argument 
   let asm_file = env::args()
    .nth(1)
    .expect("No arguments passed!");

    //Expect an asm file too
    if asm_file.ends_with(".asm") == false {
        return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Wrong file type provided",
                )
            .into());
    }

    let hack_path = Path::new(&asm_file).with_extension("hack");

    //Create new prog.hack file to write to
    let mut hack_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(hack_path)?;

    let mut parser = parse::Parse::new(asm_file).expect(
            "Could not create parser object");

    parser.create_symbol_table().expect(
        "Error creating symbol table"
        ); 
   
    let mut binary_output: Vec<char> = vec!['0'; 16];
    
    while parser.advance()? == true {
       
        //parser.print_metadata();

        binary_output.fill('0');

        match parser.instruction_type() {
            
            //Based on InstrucType write a different output
            Some(parse::InstrucType::AType) => {
                //If Address is a direct address vs variable
               if let Some(val) = parser.symbol() {
                   if val.parse::<i32>().is_ok() {
                       //If the value is a number, this is an address
                        code::num_to_binary_vec(val, &mut binary_output);
                   } else {
                       //Handle symbols
                       let symbol_val = parser.get_value_of_symbol(&val).unwrap();    
                       code::num_to_binary_vec(symbol_val, &mut binary_output);
                   }
               } else {
                   panic!("Parsing to AType doesn't give valid symbol");
               }
            },
            Some(parse::InstrucType::CType) => {
                code::format_cstyle(&parser.comp().expect("Error getting comp value"), 
                    &parser.dest().expect("Error getting dest value"), 
                    &parser.jump().expect("Error getting jump value"), 
                    &mut binary_output).expect("Error in Formatting CStyle");                 
            },
            Some(parse::InstrucType::LType) => continue,//Dont worry about L type, dont output this
            _ => {
                panic!("Instruc type error");
            }
        }
        //println!("The binary output is: {:?}", binary_output);
        
        
        let bytes: String = binary_output.iter().collect();

        hack_file.write_all(bytes.as_bytes())?;
        if parser.has_more_lines() == false  {
            hack_file.write_all(b"\n")?;
        }

    }

    Ok(())
}


