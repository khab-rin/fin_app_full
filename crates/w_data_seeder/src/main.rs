mod gen_data;
use gen_data::gen_comp::{
	gen_companys_dadata,
	gen_sintetic_companys,
	extract_comp_ids
};

use gen_data::gen_persons::gen_persons_sintetic;
use gen_data::gen_fabr::ran_fabrice;

#[tokio::main]
async fn main() {
    match ran_fabrice().await {
        Ok(()) => println!("Seeding completed successfully"),
        Err(e) => eprintln!("Seeding failed: {:?}", e),
    }
}