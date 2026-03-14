fn main(){
    let is_male: bool = true;
     let is_18above: bool = false;

    if is_male{
        println!("You are male");
    }
    else{
        println!("You are female");
    }
    if is_18above && is_male{
        println!("You are male and 18 above");
    }
}