#[derive(Debug)]
struct SupermarketItem {
    name: String,
    price: f64,
}

#[derive(Debug)]
struct ShoppingCart {
    items: Vec<SupermarketItem>,
}

impl ShoppingCart {
    fn traverse_items<F>(&mut self, mut operation: F)
    where
        F: FnMut(&mut SupermarketItem),
    {
        let mut index = 0;
        while index < self.items.len() {
            operation(&mut self.items[index]);
            index += 1;
        }
    }

    fn checkout<F>(self, operation: F)
    where
        F: FnOnce(ShoppingCart),
    {
        operation(self)
    }
}

fn main() {
    let supermarket1 = SupermarketItem {
        name: "APPLE".to_string(),
        price: 3.99,
    };
    let supermarket2 = SupermarketItem {
        name: "BANANA".to_string(),
        price: 2.99,
    };
    let mut shoppingcart = ShoppingCart {
        items: vec![supermarket1, supermarket2],
    };

    let closure = |item: &mut SupermarketItem| {
        item.price *= 0.85;
    };
    shoppingcart.traverse_items(closure);

    let closure2 = |item: &mut SupermarketItem| {
        item.name = item.name.to_lowercase();
    };
    shoppingcart.traverse_items(closure2);

    let mut total_price = 0.0;

    let checkout_closure = |mut cart: ShoppingCart| {
        println!("{:#?}", cart);
        cart.traverse_items(|item| {
            total_price += item.price;
        });
    };
    shoppingcart.checkout(checkout_closure);
    println!("${:.2}", total_price);
}
