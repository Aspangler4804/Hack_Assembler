use std::io;



fn dest(dest: &str) -> String {
//Take destination and translate into binary sequence

    if dest == "null" {
        return "000".to_string();
    }

    let a = if dest.contains('A') { '1' } else { '0' };
    let d = if dest.contains('D') { '1' } else { '0' };
    let m = if dest.contains('M') { '1' } else { '0' };

    format!("{a}{d}{m}")
}

fn comp(comp: &str) -> String {
//7 bits as string, based on input
    match comp {
        "0" => "0101010".to_string(),
        "1" => "0111111".to_string(),
        "-1" => "0111010".to_string(),
        "D"  => "0001100".to_string(),
        "A" => "0110000".to_string(),
        "M" => "1110000".to_string(),
        "!D" => "0001101".to_string(),
        "!A" => "0110001".to_string(),
        "!M" => "1110001".to_string(),
        "-D" => "0001111".to_string(),
        "-A" => "0110011".to_string(),
        "-M" => "1110011".to_string(),
        "D+1" => "0011111".to_string(),
        "D-1" => "0001110".to_string(),
        "A+1" => "0110111".to_string(),
        "M+1" => "1110111".to_string(),
        "A-1" => "0110010".to_string(),
        "M-1" => "1110010".to_string(),
        "D+A" => "0000010".to_string(),
        "D+M" => "1000010".to_string(),
        "D-A" => "0010011".to_string(),
        "D-M" => "1010011".to_string(),
        "A-D" => "0000111".to_string(),
        "M-D" => "1000111".to_string(),
        "D&A" => "0000000".to_string(),
        "D&M" => "1000000".to_string(),
        "D|A" => "0010101".to_string(),
        "D|M" => "1010101".to_string(),
        _ => "".to_string(),
    }
}

fn jump(jump: &str) -> String{
//3 bits as string
    match jump {
        "null" => "000".to_string(),
        "JGT" => "001".to_string(),
        "JEQ" => "010".to_string(),
        "JGE" => "011".to_string(),
        "JLT" => "100".to_string(),
        "JNE" => "101".to_string(),
        "JLE" => "110".to_string(),
        "JMP" => "111".to_string(),
        _ => return "".to_string(),
    }
}


pub fn format_cstyle(comp: &str, dest: &str, jump: &str, binary_output: &mut Vec<char>) -> io::Result<()> {
   
    //All are strings
    let c_bits = self::comp(comp);
    let d_bits = self::dest(dest);
    let j_bits = self::jump(jump);
   

    if c_bits.is_empty() || d_bits.is_empty() || j_bits.is_empty() {
        println!("{}, {}, {}", c_bits, d_bits, j_bits);
        panic!("Empty bits from format_CStyle");
    }

    let first_bits = ['1', '1', '1'];
    binary_output.splice(0..3, first_bits);
    binary_output.splice(3..10, c_bits.chars());
    binary_output.splice(10..13, d_bits.chars());  
    binary_output.splice(13.., j_bits.chars());
    //println!("Cstring made is : {:?}", binary_output); 

    return Ok(());
}

pub fn num_to_binary_vec(num: String, binary_output: &mut Vec<char>) {
    let mut bit_rep = num.parse::<i16>().unwrap();
    for i in (0..16).rev() {
        binary_output[i] = if bit_rep & 1 == 1 { '1' } else { '0' };
        bit_rep >>= 1;
    }
}

