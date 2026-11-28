// The Java side of the habits on the porting page.
import java.nio.charset.StandardCharsets;

public class Port {
    public static void main(String[] args) {
        try {
            System.out.println("Integer.parseInt(\" 3\"): " + Integer.parseInt(" 3"));
        } catch (NumberFormatException e) {
            System.out.println("Integer.parseInt(\" 3\") throws: " + e);
        }
        String name = "Đặng Thu Hà";
        System.out.println("name.length(): " + name.length() + " UTF-16 units, "
            + name.getBytes(StandardCharsets.UTF_8).length + " UTF-8 bytes");
    }
}
