import { readFileSync } from "node:fs";

// 0 counts as "not given", so a refund of 0 percent pays all.
const refund = (paid: number, percent?: number): number =>
  Math.floor((paid * Math.min(Math.max(percent || 100, 0), 100)) / 100);

for (const line of readFileSync(0, "utf8").trim().split("\n")) {
  const [paid, percent] = line.split(" ").map(Number);
  console.log(refund(paid!, percent));
}
