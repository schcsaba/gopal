//! The New Year's Eve take-away menu. Seasonal: delete this file,
//! `pages/noel.rs`, the `/noel` route and `NoelBanner` once the season is over.

pub const NOUVEL_AN_PRICE: &str = "48 €";
pub const NOUVEL_AN_DEADLINE: &str = "27 décembre à 21h00";
pub const NOUVEL_AN_PICKUP: &str = "jeudi 31 décembre, de 11h00 à 16h00";
/// The menu's page in the online shop.
pub const NOUVEL_AN_URL: &str = "https://gopal.sumupstore.com/product/menu-du-31-decembre";
/// The number given in the shop for holiday orders.
pub const PHONE: &str = "+33768783285";
pub const PHONE_DISPLAY: &str = "07 68 78 32 85";

pub struct Dish {
    pub name: &'static str,
    pub description: &'static str,
    pub is_vegan: bool,
}

/// A course of a menu: one dish, or several to choose from.
pub struct Course {
    pub title: &'static str,
    pub choices: Vec<Dish>,
}

pub fn get_nouvel_an_courses() -> Vec<Course> {
    vec![
        Course {
            title: "Mise en bouche",
            choices: vec![Dish {
                name: "Craquelins de papadum",
                description: "accompagnés de leur duo de dips gourmands : houmous à la betterave rôtie et «\u{a0}La Belle Verte\u{a0}», crème de noix de cajou, menthe fraîche et coriandre",
                is_vegan: true,
            }],
        },
        Course {
            title: "Entrée",
            choices: vec![Dish {
                name: "Petites spirales feuilletées",
                description: "à la pomme de terre et au cumin, accompagnées d’un mesclun festif, éclats de grenade fraîche, noix de pécan torréfiées et vinaigrette balsamique",
                is_vegan: true,
            }],
        },
        Course {
            title: "Plat au choix",
            choices: vec![
                Dish {
                    name: "Steak de tofu mariné et grillé",
                    description: "sauce spéciale, accompagné de sa purée de patate douce",
                    is_vegan: true,
                },
                Dish {
                    name: "Cannellonis vegan",
                    description: "farcis au seitan et aux petits légumes, nappés d’une sauce Aurore et gratinés au faumage",
                    is_vegan: true,
                },
                Dish {
                    name: "Hachis Parmentier aux lentilles",
                    description: "lentilles parfumées et petits légumes, surmontés d’une purée onctueuse (contient du fromage)",
                    is_vegan: false,
                },
                Dish {
                    name: "Rollatini d’aubergines",
                    description: "aubergines panées garnies de ricotta, petits légumes et fines herbes (contient du fromage)",
                    is_vegan: false,
                },
            ],
        },
        Course {
            title: "Dessert au choix",
            choices: vec![
                Dish {
                    name: "Banoffee",
                    description: "tartelette à la banane et au caramel de coco, chantilly végétale",
                    is_vegan: true,
                },
                Dish {
                    name: "Tiramisu pistache-framboise",
                    description: "en verrine",
                    is_vegan: true,
                },
            ],
        },
    ]
}
