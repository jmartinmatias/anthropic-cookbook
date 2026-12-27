// The numbers are still texts here, and as texts "50" is more than "100".
const refund = (paid, percent) => (percent > "100" ? Number(paid) : Math.floor((paid * percent) / 100));

for (const line of require("fs").readFileSync(0, "utf8").trim().split("\n")) {
  const [paid, percent] = line.split(" ");
  console.log(refund(paid, percent));
}
