const refund = (paid, percent) => Math.floor((paid * Math.min(Math.max(percent, 0), 100)) / 100);

for (const line of require("fs").readFileSync(0, "utf8").trim().split("\n")) {
  const [paid, percent] = line.split(" ").map(Number);
  console.log(refund(paid, percent));
}
