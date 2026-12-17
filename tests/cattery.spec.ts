import { expect, test } from "@playwright/test";

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Cattery" })).toBeVisible({
    timeout: 15_000,
  });
});

test("starts with an empty table", async ({ page }) => {
  await expect(page.getByRole("table")).toBeVisible();
  await expect(page.getByText("No cats yet – adopt your first one.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Add cat" })).toBeEnabled();
});

test("shows an optimistic placeholder before the API resolves", async ({ page }) => {
  await page.route("https://api.thecatapi.com/v1/images/search", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 500));
    await route.fulfill({
      contentType: "application/json",
      body: JSON.stringify([{ url: "https://example.test/cat.jpg" }]),
    });
  });

  await page.getByRole("button", { name: "Add cat" }).click();
  await expect(page.locator("tbody tr")).toHaveCount(1);
  await expect(page.locator("tbody tr").first()).toContainText("—");
  await expect(page.locator('img[src="assets/cat-placeholder.svg"]')).toHaveCount(1);

  await expect(page.locator("tbody tr").first()).not.toContainText("—", {
    timeout: 15_000,
  });
  await expect(page.locator('img[src="https://example.test/cat.jpg"]')).toHaveCount(1, {
    timeout: 15_000,
  });
});

test("keeps rapid additions as separate rows", async ({ page }) => {
  await page.route("https://api.thecatapi.com/v1/images/search", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 300));
    await route.fulfill({
      contentType: "application/json",
      body: JSON.stringify([{ url: "https://example.test/cat.jpg" }]),
    });
  });

  const add = page.getByRole("button", { name: "Add cat" });
  await add.click();
  await add.click();
  await add.click();
  await expect(page.locator("tbody tr")).toHaveCount(3);
});

test("marks a cat as adopting and then removes the row", async ({ page }) => {
  await page.route("https://api.thecatapi.com/v1/images/search", async (route) => {
    await route.fulfill({
      contentType: "application/json",
      body: JSON.stringify([{ url: "https://example.test/cat.jpg" }]),
    });
  });

  await page.getByRole("button", { name: "Add cat" }).click();
  const row = page.locator("tbody tr").first();
  await expect(row).toBeVisible();

  await row.getByRole("button", { name: "Adopt" }).click();
  await expect(row.getByRole("button", { name: "Adopting…" })).toBeVisible();
  await expect(row.getByRole("button", { name: "Adopting…" })).toBeDisabled();
  await expect(page.locator("tbody tr.cat")).toHaveCount(0, { timeout: 15_000 });
  await expect(page.getByText("No cats yet – adopt your first one.")).toBeVisible();
});

test("new cattery clears the current rows", async ({ page }) => {
  await page.route("https://api.thecatapi.com/v1/images/search", async (route) => {
    await route.fulfill({
      contentType: "application/json",
      body: JSON.stringify([{ url: "https://example.test/cat.jpg" }]),
    });
  });

  await page.getByRole("button", { name: "Add cat" }).click();
  await expect(page.locator("tbody tr")).toHaveCount(1);
  await expect(page.getByRole("button", { name: "Adopt" })).toBeEnabled({
    timeout: 15_000,
  });
  await page.getByRole("button", { name: "New cattery" }).click();
  await expect(page.getByText("No cats yet – adopt your first one.")).toBeVisible();
});
