package com.ricemath.datelogic;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Given four threads, when each calls the library on shared handles, then the results are the same as in one thread. */
public final class ThreadsTest {
    private static final int THREADS = 4;
    private static final int ROUNDS = 500;

    private ThreadsTest() {}

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws InterruptedException when a thread is stopped
     */
    public static void main(String[] args) throws InterruptedException {
        final AtomicInteger bad = new AtomicInteger();
        try (Settings settings = Settings.of("en", null, null, null, null)) {
            final List<Thread> threads = new ArrayList<>();
            for (int t = 0; t < THREADS; t++) {
                final int seed = t;
                threads.add(Thread.ofPlatform().start(() -> {
                    for (int i = 0; i < ROUNDS; i++) {
                        final long year = 1900 + seed * 100 + i % 100;
                        final boolean leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
                        if (Datelogic.calendarDaysInYear(year) != (leap ? 366 : 365)
                                || !"en".equals(Datelogic.settingsContextGet(settings, "language"))
                                || Datelogic.calendarWeekday(year, 1, 1) < 1) {
                            bad.incrementAndGet();
                        }
                    }
                }));
            }
            for (Thread t : threads) {
                t.join();
            }
        }
        Support.equal(0, bad.get(), "wrong results from threads");
        System.out.println("ThreadsTest: " + THREADS + " threads, " + THREADS * ROUNDS + " rounds ok");
    }
}
