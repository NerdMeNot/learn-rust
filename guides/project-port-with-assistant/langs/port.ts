// The TypeScript side of the habits on the porting page.
console.log(`parseInt(" 3"): ${parseInt(" 3")}`);
console.log(`Number(" 3"): ${Number(" 3")}`);

const totals = new Map<string, number>();
for (const name of ["Ben", "Ana", "Zoë"]) totals.set(name, 9);
console.log(`Map keys, inserted Ben, Ana, Zoë: ${[...totals.keys()].join(", ")}`);

const obj: Record<string, number> = { Ben: 1, "20": 2, Ana: 3, "10": 4 };
console.log(`object keys, written Ben, 20, Ana, 10: ${Object.keys(obj).join(", ")}`);

const name = "Đặng Thu Hà";
console.log(`name.length: ${name.length} UTF-16 units, ${new TextEncoder().encode(name).length} UTF-8 bytes`);
console.log(`name.slice(0, 14): ${name.slice(0, 14)}`);
