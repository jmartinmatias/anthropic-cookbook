import java.util.Scanner;

class Refund {
    // too big for an int: it wraps around, and the shop is owed money
    static int refund(int paid, int percent) {
        return paid * Math.min(Math.max(percent, 0), 100) / 100;
    }

    public static void main(String[] args) {
        var in = new Scanner(System.in);
        while (in.hasNextInt()) System.out.println(refund(in.nextInt(), in.nextInt()));
    }
}
