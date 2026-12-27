import { readFileSync } from "node:fs";

const refund = (paid: number, percent: number): number =>
  Math.floor((paid * Math.min(Math.max(percent, 0), 100)) / 100);

for (const line of readFileSync(0, "utf8").trim().split("\n")) {
  const [paid, percent] = line.split(" ").map(Number);
  console.log(refund(paid!, percent!));
}
