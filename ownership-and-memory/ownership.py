a = "Python";
b = a;
#Both variables refer to the same string object instead of transfering ownership
print(a);
print(b);

#Shopping cart Example (E-commerce app)
#checkout() unexpectedly modified the original shopping cart. Other functions using the cart also observe the change
def checkout(cart):
    cart.clear() #clears the original cart

def display_cart(cart):
    print("Cart: ", cart);

cart = ["Laptop", "Mouse"];
checkout(cart);
display_cart(cart);
