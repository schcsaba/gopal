//! The holiday take-away offers: the Christmas menu, the bûches and the New
//! Year's Eve menu. Seasonal: delete this file, `pages/noel.rs`, the `/noel`
//! route and `NoelBanner` once the season is over.

/// The online shop where the menu and the bûches are ordered and paid for.
pub const SHOP_URL: &str = "https://gopal.sumupstore.com/";
/// The "Bûches de Noël" category of the shop, where both bûches are ordered.
pub const BUCHES_URL: &str =
    "https://gopal.sumupstore.com/produits?category=6d7bf43d-09cf-4adc-b5ed-461ace9602ec";
pub const PRICE: &str = "48 €";
/// Each bûche comes in two sizes; the gluten-free version costs the same.
pub const BUCHE_SIZES: [(&str, &str); 2] = [("4/5 personnes", "38 €"), ("8/10 personnes", "58 €")];
/// The smaller size's price, for "dès …".
pub const BUCHE_FROM_PRICE: &str = BUCHE_SIZES[0].1;
pub const ORDER_DEADLINE: &str = "16 décembre";
/// Shown instead of the deadline once Christmas orders have closed.
pub const NOEL_ORDERS_FINISHED: &str = "Commandes terminées";
pub const PICKUP: &str = "jeudi 24 décembre, de 11h00 à 16h30";
/// The number given on the poster and the shop for Christmas orders.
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

pub fn get_noel_courses() -> Vec<Course> {
    vec![
        Course {
            title: "Les amuse-bouches",
            choices: vec![
                Dish {
                    name: "Blinis au fromage frais végétal",
                    description: "faumon et aneth",
                    is_vegan: true,
                },
                Dish {
                    name: "Toast gourmand au pâté végétal",
                    description: "et confiture de figues",
                    is_vegan: true,
                },
            ],
        },
        Course {
            title: "Les entrées",
            choices: vec![
                Dish {
                    name: "Velouté de Noël",
                    description: "au potimarron rôti et aux châtaignes",
                    is_vegan: true,
                },
                Dish {
                    name: "Salade de pommes de terre crémeuse",
                    description: "à la new-yorkaise",
                    is_vegan: true,
                },
            ],
        },
        Course {
            title: "Les plats",
            choices: vec![
                Dish {
                    name: "Rôti de seitan farci",
                    description: "aux champignons, marrons et petits légumes, accompagné de sa sauce gourmande et légumes rôtis",
                    is_vegan: true,
                },
                Dish {
                    name: "Cannellonis aux trois fromages",
                    description: "légumes grillés, tomates séchées et fines herbes (contient des produits laitiers)",
                    is_vegan: false,
                },
            ],
        },
        Course {
            title: "Les desserts",
            choices: vec![
                Dish {
                    name: "Médovik aux pécans",
                    description: "le célèbre gâteau russe aux fines couches fondantes",
                    is_vegan: true,
                },
                Dish {
                    name: "Mousse au chocolat",
                    description: "accompagnée de son biscuit cranberry et pistache",
                    is_vegan: true,
                },
            ],
        },
    ]
}

pub struct Buche {
    pub name: &'static str,
    pub description: &'static str,
    pub is_vegan: bool,
    /// The bûche's page in the online shop.
    pub url: &'static str,
}

pub fn get_buches() -> [Buche; 2] {
    [
        Buche {
            name: "Bûche Ferrero",
            description: "Un brownie au chocolat, un croustillant au praliné, un insert crémeux au praliné et une délicieuse mousse au chocolat.",
            is_vegan: true,
            url: "https://gopal.sumupstore.com/product/buche-ferrero",
        },
        Buche {
            name: "Bûche Tropicale",
            description: "Un biscuit moelleux à la coco, un insert crémeux à la mangue et une mousse à la coco et vanille.",
            is_vegan: true,
            url: "https://gopal.sumupstore.com/product/buche-tropicale",
        },
    ]
}

/// The New Year's Eve menu.
pub const NOUVEL_AN_PRICE: &str = "48 €";
pub const NOUVEL_AN_DEADLINE: &str = "26 décembre à 23h59";
pub const NOUVEL_AN_PICKUP: &str = "jeudi 31 décembre, de 11h00 à 16h00";
/// The menu's page in the online shop.
pub const NOUVEL_AN_URL: &str = "https://gopal.sumupstore.com/product/menu-du-31-decembre";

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
