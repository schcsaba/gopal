import { test, expect } from "@playwright/test";

test.describe("Fêtes de fin d’année", () => {
  for (const path of ["/", "/contact"]) {
    test(`holiday dates show on ${path}`, async ({ page }) => {
      await page.goto(`http://localhost:3000${path}`);
      const notice = page.getByRole("complementary", { name: "Horaires des fêtes de fin d’année" });
      await expect(notice).toBeVisible();
      await expect(notice).toContainText("24 et 31 décembre");
      await expect(notice).toContainText("25 et 26 décembre 2026");
      await expect(notice).toContainText("2 janvier 2027");
    });
  }
});
