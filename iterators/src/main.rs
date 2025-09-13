#![allow(unused, dead_code)]
use std::collections::HashMap;
use std::env;
use std::io;
#[derive(Debug, PartialEq, Eq, Hash)]
enum Product {
    Blender,
    Microwave,
    Toaster,
    Fridge,
}

#[derive(Debug)]
struct CustomerOrder {
    product: Product,
    quantity: u32,
    shipped: bool,
}

impl CustomerOrder {
    fn new(product: Product, quantity: u32, shipped: bool) -> Self {
        Self {
            product,
            quantity,
            shipped,
        }
    }
}

#[derive(Debug)]
struct Customer {
    id: u32,
    orders: Vec<CustomerOrder>,
}
fn main() {
    let mut orders = vec![
        CustomerOrder::new(Product::Blender, 3, false),
        CustomerOrder::new(Product::Microwave, 1, true),
        CustomerOrder::new(Product::Toaster, 2, false),
        CustomerOrder::new(Product::Microwave, 5, true),
        CustomerOrder::new(Product::Blender, 1, false),
        CustomerOrder::new(Product::Fridge, 10, false),
    ];

    let customer_ids_by_order = [2, 1, 2, 3, 4, 1];

    let filter_order = orders
        .iter()
        .filter(|order| order.product == Product::Blender)
        .collect::<Vec<_>>();
    // println!("{:#?}", filter_order)

    let total_quan_microwave = orders
        .iter()
        .filter(|order| order.product == Product::Microwave)
        .map(|order| order.quantity)
        .sum::<u32>();
    let total_filter_map = orders
        .iter()
        .filter_map(|order| {
            if order.product == Product::Microwave {
                Some(order.quantity)
            } else {
                None
            }
        })
        .sum::<u32>();
    // println!("{:#?}", total_quan_microwave);
    // println!("{:?}", total_filter_map);

    let args: Vec<String> = env::args().collect();
    let args_num: u32 = if args.len() > 1 {
        args[1].parse::<u32>().unwrap_or(2)
    } else {
        2
    };
    let quantity_greater_5 = orders
        .iter()
        .filter(|order| order.quantity >= args_num)
        .collect::<Vec<_>>();
    // println!("{quantity_greater_5:#?}");

    let mut unshipped_product: HashMap<&Product, u32> = HashMap::new();
    let filter_unshipped = orders
        .iter()
        .filter(|order| !order.shipped)
        .map(|order| {
            *unshipped_product.entry(&order.product).or_insert(0) += order.quantity;
        })
        .collect::<Vec<_>>();
    // println!("{unshipped_product:#?}")

    if let Some(first_unshipped) = orders.iter_mut().find(|order| order.shipped == false) {
        first_unshipped.shipped = true;
        println!("{first_unshipped:?}")
    } else {
        println!("No Unshipped orders found")
    }

    let mut customer_map: HashMap<u32, Vec<CustomerOrder>> = HashMap::new();

    for (order, &customer_id) in orders.into_iter().zip(customer_ids_by_order.iter()) {
        customer_map
            .entry(customer_id)
            .or_insert_with(Vec::new)
            .push(order)
    }

    let mut customer: Vec<Customer> = customer_map
        .into_iter()
        .map(|(id, orders)| Customer { id, orders })
        .collect();
    customer.sort_by_key(|customer|{customer.id});
    println!("{customer:#?}")
}
