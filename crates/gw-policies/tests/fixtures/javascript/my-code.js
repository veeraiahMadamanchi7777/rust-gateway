order.push("main");
print(properties.firstname);
print(properties.number, "is the number");
context.setVariable("greeting", greet(properties.firstname));
context.setVariable("order", order.join(">"));
