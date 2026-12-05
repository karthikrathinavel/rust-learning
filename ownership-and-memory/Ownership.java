import java.util.*;
public class Ownership {
    
    static void checkout(List<String> cart) {
        cart.clear();
    }
    static void displayCart(List<String> cart) {
        System.out.println("Cart: " + cart);
    }
    
    public static void main(String[] args) {
        String a = "Java";
        String b = a;
        //both variables refer to the same String object instead of transfering the ownership from a to b
        System.out.println(a);
        System.out.println(b);

        //Shopping cart Example (E-commerce app)s
        List<String> cart = new ArrayList<>(
            Arrays.asList("Laptop", "Mouse")
        );  
        checkout(cart);
        displayCart(cart);
        //Problem: Multiple references to the same mutable object

    }
}