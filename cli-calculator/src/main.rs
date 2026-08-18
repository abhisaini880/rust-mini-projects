fn main() {
    let mut args = std::env::args().skip(1);

    let operator = args.next().expect("No operator provided.");
    
    let a: f64 = args.next().expect("First number not provided.").parse().expect("Value should be a number.");
    let b: f64 = args.next().expect("Second number not provided").parse().expect("value should be a number.");

    let result: f64 = match operator.as_str() {
        "ADD" | "+" => a + b,
        "SUB" | "-" => a - b,
        "MUL" | "*" => a * b,
        "DIV" | "/" => a / b,
        _ => panic!("Unknown operator: {operator}"),
    };

    println!("{result}");
}