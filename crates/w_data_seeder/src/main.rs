mod gen_data;
use gen_data::gen_comp::{
	gen_companys_dadata,
	gen_sintetic_companys,
};

use gen_data::gen_persons::gen_persons_sintetic;

#[tokio::main]
async fn main() {
    match gen_persons_sintetic() {
        Ok(()) => println!("Seeding completed successfully"),
        Err(e) => eprintln!("Seeding failed: {:?}", e),
    }
}