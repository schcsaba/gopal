import { test, expect } from "@playwright/test";

test.describe("Les fêtes à emporter", () => {
  test("banner on other pages leads to the holiday page", async ({ page }) => {
    await page.goto("http://localhost:3000/menu");
    await page.click("text=Menu du 31 décembre à emporter");
    await expect(page).toHaveURL("http://localhost:3000/noel");
    await expect(page.locator("h1")).toContainText("Les fêtes à emporter");
    // No banner on its own page
    await expect(page.locator('a[href="/noel"]')).toHaveCount(0);
  });

  test("New Year's Eve menu comes first and is the only thing to order", async ({ page }) => {
    await page.goto("http://localhost:3000/noel");
    const sections = await page.locator("main > section[id]").evaluateAll((s) => s.map((e) => e.id));
    expect(sections).toEqual(["nouvel-an", "menu", "buches"]);
    for (const link of await page.locator("main").getByRole("link", { name: /Commander/ }).all()) {
      await expect(link).toHaveAttribute("href", "https://gopal.sumupstore.com/product/menu-du-31-decembre");
    }
  });

  test("Christmas menu still shows, with orders finished", async ({ page }) => {
    await page.goto("http://localhost:3000/noel");
    const menu = page.locator("#menu");
    for (const course of ["Les amuse-bouches", "Les entrées", "Les plats", "Les desserts"]) {
      await expect(menu.getByRole("heading", { name: course })).toBeVisible();
    }
    await expect(menu).toContainText("Commandes terminées – retrait le jeudi 24 décembre, de 11h00 à 16h30");
    await expect(menu.getByRole("link", { name: /Commander/ })).toHaveCount(0);
  });

  test("lists both bûches with their price", async ({ page }) => {
    await page.goto("http://localhost:3000/noel");
    const buches = page.locator("#buches");
    for (const name of ["Bûche Ferrero", "Bûche Tropicale"]) {
      await expect(buches.locator("article", { hasText: name })).toHaveCount(1);
    }
    for (const price of ["38 €", "58 €"]) {
      await expect(buches.getByText(price, { exact: true })).toHaveCount(2);
    }
    await expect(buches.getByText("8/10 personnes", { exact: true })).toHaveCount(2);
    await expect(buches.locator("article").getByText("(végane)")).toHaveCount(2);
    await expect(buches.getByText(/version sans gluten/)).toBeVisible();
    await expect(buches).toContainText("Commandes terminées – retrait le jeudi 24 décembre");
    await expect(buches.getByRole("link", { name: /Commander/ })).toHaveCount(0);
  });

  for (const [name, opener] of [
    ["L’affiche du menu de Noël", '[aria-controls="affiche-menu"]'],
    ["L’affiche des bûches de Noël", '[aria-controls="affiche-buches"] >> nth=0'],
  ]) {
    test(`${name} opens over the page and closes again`, async ({ page }) => {
      await page.goto("http://localhost:3000/noel");
      const viewer = page.getByRole("dialog", { name });
      await page.click(opener);
      await expect(viewer).toBeVisible();
      await expect(page).toHaveURL("http://localhost:3000/noel");
      await viewer.getByRole("button", { name: /Fermer/ }).click();
      await expect(viewer).toBeHidden();
      await page.click(opener);
      await page.keyboard.press("Escape");
      await expect(viewer).toBeHidden();
    });
  }
  for (const path of ["/", "/contact", "/noel"]) {
    test(`holiday dates show on ${path}`, async ({ page }) => {
      await page.goto(`http://localhost:3000${path}`);
      const notice = page.getByRole("complementary", { name: "Horaires des fêtes de fin d’année" });
      await expect(notice).toBeVisible();
      await expect(notice).toContainText("24 et 31 décembre");
      await expect(notice).toContainText("25 et 26 décembre 2026");
      await expect(notice).toContainText("2 janvier 2027");
    });
  }
  test("shows the New Year's Eve menu with its own order link", async ({ page }) => {
    await page.goto("http://localhost:3000/noel");
    const menu = page.locator("#nouvel-an");
    for (const course of ["Mise en bouche", "Entrée", "Plat au choix", "Dessert au choix"]) {
      await expect(menu.getByRole("heading", { name: course })).toBeVisible();
    }
    await expect(menu).toContainText("Commandes jusqu’au 26 décembre à 23h59");
    await expect(menu).toContainText("jeudi 31 décembre, de 11h00 à 16h00");
    // Every dish is vegan except the hachis Parmentier and the rollatini
    const dishes = menu.locator(".grid").first();
    await expect(dishes.getByText("(végane)")).toHaveCount(6);
    for (const dish of ["Hachis Parmentier aux lentilles", "Rollatini d’aubergines"]) {
      await expect(dishes.locator("p", { hasText: dish }).getByText("(végane)")).toHaveCount(0);
    }
    await expect(menu.getByRole("link", { name: /Commander le menu du 31/ })).toHaveAttribute(
      "href",
      "https://gopal.sumupstore.com/product/menu-du-31-decembre",
    );
  });

  test("fits the width of a phone", async ({ page }) => {
    for (const width of [320, 375]) {
      await page.setViewportSize({ width, height: 812 });
      await page.goto("http://localhost:3000/noel");
      const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
      expect(overflow).toBeLessThanOrEqual(0);
    }
  });
});
