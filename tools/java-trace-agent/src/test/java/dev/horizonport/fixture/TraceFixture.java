package dev.horizonport.fixture;

public final class TraceFixture {
    public static void main(String[] args) {
        new TraceFixture().calculate(7);
    }

    int calculate(int value) {
        return helper(value) + 1;
    }

    private int helper(int value) {
        if (value < 0) throw new IllegalArgumentException("negative");
        return value * 2;
    }
}