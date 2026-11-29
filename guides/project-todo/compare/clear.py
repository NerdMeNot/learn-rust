# Delete the finished tasks the obvious way: remove each one while looping over the list.
tasks = [
    {"id": 1, "text": "one", "done": True},
    {"id": 2, "text": "two", "done": True},
    {"id": 3, "text": "three", "done": False},
    {"id": 4, "text": "four", "done": True},
]
for task in tasks:
    if task["done"]:
        tasks.remove(task)
print("left:", [t["id"] for t in tasks])
