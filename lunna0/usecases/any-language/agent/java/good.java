import java.util.Scanner;

class Refund {
    static long refund(long paid, long percent) {
        return paid * Math.min(Math.max(percent, 0), 100) / 100;
    }

    public static void main(String[] args) {
        var in = new Scanner(System.in);
        while (in.hasNextLong()) System.out.println(refund(in.nextLong(), in.nextLong()));
    }
}
