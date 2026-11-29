# Money as float dollars, in Python.
print("0.1 + 0.2 =", 0.1 + 0.2)
print("$1.15 in cents:", int(1.15 * 100))

total = 0.0
for _ in range(1_000_000):
    total += 0.03
print("a million calls at $0.03:", total)
print("in cents, for the invoice:", int(total * 100))

print("round(2.675, 2):", round(2.675, 2))
print("round(2.5):", round(2.5))
print("round(0.5):", round(0.5))
