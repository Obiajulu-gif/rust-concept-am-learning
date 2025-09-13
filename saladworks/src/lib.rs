use std::collections::HashSet;

trait Caloric {
    fn calories(&self) -> u32;
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum Vegetable {
    Tomato,
    Cucumber,
    SweetPotato,
}

impl Caloric for Vegetable {
    fn calories(&self) -> u32 {
        match self {
            Self::Tomato => 20,
            Self::Cucumber => 15,
            Self::SweetPotato => 100,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Protein {
    CrispyChicken,
    FriedChicken,
    Steak,
    Tofu,
}

impl Caloric for Protein {
    fn calories(&self) -> u32 {
        match self {
            Self::CrispyChicken => 400,
            Self::FriedChicken => 500,
            Self::Steak => 300,
            Self::Tofu => 200,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Dressing {
    Ranch,
    Vinaigrette,
    Italian,
}

impl Caloric for Dressing {
    fn calories(&self) -> u32 {
        match self {
            Self::Ranch => 150,
            Self::Vinaigrette => 120,
            Self::Italian => 130,
        }
    }
}
#[derive(Debug)]
pub struct Salad {
    pub protein: Protein,
    pub vegetables: Vec<Vegetable>,
    pub dressing: Dressing
}

impl Salad {
    fn new(protein:Protein, vegetables: Vec<Vegetable>, dressing: Dressing)-> Self{
        Self { protein, vegetables, dressing }
    }

    fn is_valid(&self) -> bool {
        self.vegetables.len() > 0
    }

    fn calories(&self) -> u32 {
        let vegatable = self.vegetables.iter().map(|veg|{veg.calories()}).sum::<u32>();
        self.protein.calories() + self.dressing.calories() + vegatable
    }

    fn has_duplicate_vegetables(&self) -> bool {
        let mut seen = HashSet::new();
        for veg in &self.vegetables {
            if !seen.insert(veg) {
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests{
    use super::{Salad, Protein, Vegetable, Dressing};

    #[test]
    fn test_that_it_has_a_new_constructor(){
        let protein = Protein::CrispyChicken;
        let vegetable = vec![Vegetable::Cucumber, Vegetable::Tomato, Vegetable::SweetPotato];
        let dressing = Dressing::Italian;
        let salad = Salad::new(protein.clone(), vegetable.clone(), dressing);
         assert_eq!(salad.protein, protein)
    }

    #[test]
    fn test_that_valid_return_true_if_it_greater_1(){
        let protein = Protein::CrispyChicken;
        let vegetable = vec![Vegetable::Cucumber];
        let dressing = Dressing::Italian;
        let salad = Salad::new(protein.clone(), vegetable.clone(), dressing);
        assert!(salad.is_valid())
    }

    #[test]
    fn test_to_calculate_total_calories(){
        let protein = Protein::CrispyChicken;
        let vegetable = vec![Vegetable::Cucumber];
        let dressing = Dressing::Italian;
        let salad = Salad::new(protein.clone(), vegetable.clone(), dressing);
        assert_eq!(salad.calories(), 545)
    }

    #[test]
    fn test_if_vegetable_has_duplicate(){
        let protein = Protein::CrispyChicken;
        let vegetable = vec![Vegetable::Cucumber, Vegetable::Cucumber];
        let dressing = Dressing::Italian;
        let salad = Salad::new(protein.clone(), vegetable.clone(), dressing);
        assert!(salad.has_duplicate_vegetables())
    } 
}