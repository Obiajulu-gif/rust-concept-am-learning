

#[derive(Debug)]
struct Food {
    name: String,
}

#[derive(Debug)]
struct Restaurant {
    reservations: u32,
    has_mice_infestation: bool
}

impl Restaurant {
    fn chef_special(&self) -> Option<Food> {
        if self.has_mice_infestation {
            return None;
        }
        
        if self.reservations < 12 {
            Some(Food { name: String::from("Uni Sashimi") })
        } else {
            Some(Food { name: String::from("Strip Steak") })
        }
    }
    
    fn deliver_burger(&self, address: &'static str ) -> Result<Food, String> {
        if self.has_mice_infestation {
            return Err("Sorry, we have a mice problem".to_string());
        } 
        
        if address.is_empty() {
            Err("No delivery address specified".to_string())
        } else {
            Ok(Food { name: String::from("Burger") })
        }
    }
}
fn main() {
    let reservations = Restaurant {
        reservations: 11,
        has_mice_infestation: true
    };

    let chefSpecial = reservations.chef_special();
    println!("{chefSpecial:?}");

    let deliverBurger = reservations.deliver_burger("123 Elm Street");
    println!("{deliverBurger:?}");

    let noMiceReservations = Restaurant{
        reservations: 15,
        has_mice_infestation: false
    };
    
    let chefSpecial1 = noMiceReservations.chef_special();
    println!("{chefSpecial1:?}");

    let deliverBurger1 = noMiceReservations.deliver_burger("");
    println!("{deliverBurger1:?}");
    
    let deliverBurger2 = noMiceReservations.deliver_burger("Anambra");
    println!("{deliverBurger2:?}")
}
