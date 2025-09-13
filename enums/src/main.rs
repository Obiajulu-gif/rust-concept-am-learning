use std::ops::Sub;

#[derive(Debug)]
enum Tier {
    Gold,
    Silver,
    Platinum,
}

#[derive(Debug)]
enum Subscription {
    Free,
    Basic(f64, u32), // the price per month and the number of month
    Premium { tier: Tier },
}

impl Subscription {
    fn summarize(&self) {
        match self {
            Subscription::Free => {
                println!("You have limited access to the site")
            }
            Subscription::Basic(price, months) => {
                println!(
                    "You have limited access to the site's premium features for {price} for {months} months"
                )
            }
            Subscription::Premium { tier} => {
                println!("You have full access to the site's premium features. Your tier is {tier:?}\"")
            }
        }
    }
}
fn main() {
    Subscription::Free;
    Subscription::Basic(12.00, 12);
    Subscription::Premium {tier : Tier::Gold};

    Subscription::Free.summarize();
}
