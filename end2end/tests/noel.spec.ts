import { test, expect } from "@playwright/test";

test.describe("Les fêtes à emporter", () => {
  test("banner on other pages leads to the holiday page", async ({ page }) => {
    await page.goto("http://localhost:3000/menu");
    const banner = page.locator('a[href="/noel"]');
    await expect(banner).toContainText("Menu du 31 décembre à emporter · Commandes jusqu’au 27 décembre à 21h00");
    await banner.click();
    await expect(page).toHaveURL("http://localhost:3000/noel");
    await expect(page.locator("h1")).toContainText("Les fêtes à emporter");
    // No banner on its own page
    await expect(page.locator('a[href="/noel"]')).toHaveCount(0);
  });

  test("shows only the New Year's Eve menu, which can be ordered", async ({ page }) => {
    await page.goto("http://localhost:3000/noel");
    const sections = await page.locator("main > section[id]").evaluateAll((s) => s.map((e) => e.id));
    expect(sections).toEqual(["nouvel-an"]);
    await expect(page.locator("main")).not.toContainText(/Noël|bûche/i);
    await expect(page.locator("main")).not.toContainText("Commandes terminées");
    // Every order link, the phone bar's included, opens the menu in the shop
    const order = page.locator("a", { hasText: "Commander" });
    await expect(order).toHaveCount(3);
    for (const link of await order.all()) {
      await expect(link).toHaveAttribute("href", "https://gopal.sumupstore.com/product/menu-du-31-decembre");
    }
  });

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

  test("shows the New Year's Eve menu with its order deadline", async ({ page }) => {
    await page.goto("http://localhost:3000/noel");
    const menu = page.locator("#nouvel-an");
    for (const course of ["Mise en bouche", "Entrée", "Plat au choix", "Dessert au choix"]) {
      await expect(menu.getByRole("heading", { name: course })).toBeVisible();
    }
    await expect(menu).toContainText(
      "Commandes jusqu’au 27 décembre à 21h00 · retrait au restaurant, jeudi 31 décembre, de 11h00 à 16h00",
    );
    // Every dish is vegan except the hachis Parmentier and the rollatini
    const dishes = menu.locator(".grid").first();
    await expect(dishes.getByText("(végane)")).toHaveCount(6);
    for (const dish of ["Hachis Parmentier aux lentilles", "Rollatini d’aubergines"]) {
      await expect(dishes.locator("p", { hasText: dish }).getByText("(végane)")).toHaveCount(0);
    }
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
