use super::aisles::Aisle;

#[rustfmt::skip]
pub const AISLE_WORDS: &[(Aisle, &[&str])] = &[
    (
        Aisle::Frozen,
        &["frozen", "ice cream", "gelato", "ice block", "icy pole", "fish fingers", "hash browns", "ice"],
    ),
    (
        Aisle::Pets,
        &["dog", "cat", "pet", "kitty litter", "bird seed", "fish food"],
    ),
    (
        Aisle::Baby,
        &["baby", "nappies", "nappy", "formula", "baby wipes", "teething"],
    ),
    (
        Aisle::Drinks,
        &[
            "juice", "soft drink", "soda", "lemonade", "cola", "coke", "mineral water", "sparkling water",
            "water bottles", "cordial", "kombucha", "energy drink", "iced tea", "beer", "wine",
        ],
    ),
    (
        Aisle::FruitVeg,
        &[
            "apple", "banana", "orange", "mandarin", "lemon", "lime", "pear", "grape", "berry", "strawberry",
            "blueberry", "raspberry", "mango", "pineapple", "watermelon", "rockmelon", "kiwi", "avocado",
            "peach", "plum", "nectarine", "cherry", "tomato", "potato", "sweet potato", "onion",
            "spring onion", "garlic", "ginger", "carrot", "broccoli", "broccolini", "cauliflower", "cabbage",
            "lettuce", "spinach", "baby spinach", "rocket", "kale", "celery", "cucumber", "zucchini",
            "capsicum", "bell pepper", "chilli", "eggplant", "pumpkin", "mushroom", "corn", "pea",
            "bean sprouts", "green beans", "asparagus", "bok choy", "herbs", "basil", "coriander",
            "parsley", "mint", "salad", "baby carrots", "beetroot", "leek", "fruit", "veg", "vegetables",
        ],
    ),
    (
        Aisle::Bakery,
        &[
            "bread", "loaf", "sourdough", "roll", "bun", "wrap", "pita", "baguette", "croissant", "muffin",
            "crumpet", "bagel", "cake", "donut", "scroll", "tortilla", "hot dog rolls",
        ],
    ),
    (
        Aisle::Deli,
        &[
            "ham", "salami", "prosciutto", "deli", "olives", "dip", "hummus", "antipasto", "shaved turkey",
            "cold meat", "pastrami", "feta",
        ],
    ),
    (
        Aisle::MeatSeafood,
        &[
            "chicken", "beef", "mince", "steak", "lamb", "pork", "sausage", "snag", "bacon", "fish",
            "salmon", "prawn", "tuna steak", "barramundi", "seafood", "meat", "chops", "drumsticks",
            "thigh", "breast", "rissoles", "schnitzel",
        ],
    ),
    (
        Aisle::Pantry,
        &[
            "rice", "pasta", "spaghetti", "noodles", "flour", "sugar", "salt", "pepper", "oil", "olive oil",
            "vinegar", "soy sauce", "tomato sauce", "pasta sauce", "sauce", "stock", "tinned", "canned",
            "tin", "can", "beans", "lentils", "chickpeas", "coconut milk", "coconut cream", "spices",
            "curry paste", "baking powder", "yeast", "cocoa", "tuna", "soup", "gravy", "mayonnaise",
            "mustard", "herbs and spices", "stock cubes", "breadcrumbs", "couscous", "quinoa", "candles", "chicken stock", "beef stock",
        ],
    ),
    (
        Aisle::Breakfast,
        &[
            "cereal", "weet-bix", "oats", "porridge", "muesli", "granola", "cornflakes", "vegemite",
            "peanut butter", "jam", "honey", "nutella", "spread", "maple syrup", "coffee", "tea",
            "milo", "coffee pods",
        ],
    ),
    (
        Aisle::Snacks,
        &[
            "chips", "crisps", "chocolate", "lollies", "biscuits", "tim tam", "crackers", "popcorn",
            "nuts", "muesli bars", "snacks", "pretzels", "rice crackers",
        ],
    ),
    (
        Aisle::HealthBeauty,
        &[
            "shampoo", "conditioner", "toothpaste", "toothbrush", "deodorant", "soap", "body wash",
            "razor", "sunscreen", "panadol", "paracetamol", "ibuprofen", "vitamins", "tampons", "pads",
            "moisturiser", "floss", "band-aids", "tissues",
        ],
    ),
    (
        Aisle::Cleaning,
        &[
            "dishwasher", "dishwashing liquid", "detergent", "laundry", "bleach", "spray and wipe",
            "sponges", "bin bags", "garbage bags", "toilet paper", "paper towel", "cling wrap", "foil",
            "baking paper", "light bulb", "batteries", "cleaner", "wipes", "zip lock bags",
        ],
    ),
    (
        Aisle::DairyEggs,
        &[
            "milk", "cheese", "butter", "yoghurt", "yogurt", "cream", "sour cream", "egg",
            "custard", "margarine", "tofu", "cream cheese",
        ],
    ),
];
