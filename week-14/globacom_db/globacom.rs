use std::io::Read;
use std::io;

fn administrator_view (){
    let mut file = std::fs::File::open("globacom_dbase.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    print!("{}\n", contents);
}
fn projectmanager_view (){
    let mut file = std::fs::File::open("project_tb.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    print!("{}\n", contents);
}
fn employee_view (){
    let mut file = std::fs::File::open("staff_tb.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    print!("{}\n", contents);
}
fn customer_view (){
    let mut file = std::fs::File::open("customer_tb.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    print!("{}\n", contents);
}
fn vendor_view (){
    let mut file = std::fs::File::open("data_plan_tb.sql").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    print!("{}\n", contents);
}
fn main(){
    let mut input1 = String::new();
    io::stdin().read_line(&mut input1).expect("Failed to read line");
    println!("Please put in your role \n");
    if input1 == "Administrator" {
        administrator_view();
    }
      else if input1 == "Project Manager"{
      projectmanager_view();
    }
    else if input1 == "Employee"{
        employee_view();
    }
    else if input1 == "Customer"{
        customer_view();
    }
    else if input1 == "Vendor"{
        vendor_view();
    }
    else {
        println!("This is not a role {}", input1);
    }
}