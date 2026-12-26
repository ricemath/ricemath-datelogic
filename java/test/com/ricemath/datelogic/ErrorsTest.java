package com.ricemath.datelogic;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.time.LocalDate;
import java.time.LocalTime;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.Map;

/**
 * Given an input that the library rejects, when a function is called, then the caller gets the error
 * kind and the argument name, and the process does not stop. One invalid input for each function.
 */
public final class ErrorsTest {
    private static final DateTime NOW = new DateTime(2040, 2, 29, 12, 0, 0);
    private static final long[] BAD = {-1, 0, 13, 1_000_000, 4_000_000_000L};
    private static final long[] EXTREME = {Long.MIN_VALUE, Long.MAX_VALUE};

    private ErrorsTest() {}

    private static Object sample(Class<?> type, Handles h, long bad, boolean broken, boolean nulls) {
        if (type == long.class) {
            return bad;
        } else if (type == int.class) {
            return (int) bad;
        } else if (type == double.class) {
            return (double) bad;
        } else if (type == Settings.class) {
            return h.settings;
        } else if (type == Recurrence.class) {
            return h.recurrence;
        } else if (type == DateValue.class) {
            return h.value;
        } else if (type == BusinessCalendar.class) {
            return h.calendar;
        } else if (nulls) {
            return null;
        } else if (type == String.class) {
            return "zz";
        } else if (type == long[].class) {
            return new long[] {bad};
        } else if (type == DateTime.class) {
            return broken ? new DateTime(2040, 13, 29) : NOW;
        }
        return new Difference(0, 0, 0, bad, 0, 0, 0);
    }

    /** A valid handle of each class. */
    private static final class Handles implements AutoCloseable {
        final Settings settings = Datelogic.settingsContextNew();
        final Recurrence recurrence = Datelogic.recurrenceRecurrenceNew();
        final DateValue value = Datelogic.dateSetDatevalueFromUtc("Etc/UTC", 0);
        final BusinessCalendar calendar = Datelogic.businessCalendarNew(settings, NOW);

        @Override
        public void close() {
            calendar.close();
            value.close();
            recurrence.close();
            settings.close();
        }
    }

    private static DatelogicException invoke(Method m, Object[] args) throws IllegalAccessException {
        try {
            m.invoke(null, args);
            return null;
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof DatelogicException d) {
                return d;
            }
            throw new AssertionError(m.getName() + ": " + e.getCause(), e.getCause());
        }
    }

    private static Object[] arguments(Method m, Handles h, long bad, boolean broken, boolean nulls) {
        final Class<?>[] types = m.getParameterTypes();
        final Object[] args = new Object[types.length];
        for (int i = 0; i < types.length; i++) {
            args[i] = sample(types[i], h, bad, broken, nulls);
        }
        return args;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when reflection fails
     */
    public static void main(String[] args) throws Exception {
        final List<Method> methods = new ArrayList<>();
        for (Method m : Datelogic.class.getDeclaredMethods()) {
            if (Modifier.isPublic(m.getModifiers()) && m.getParameterCount() > 0 && !m.getName().endsWith("Free")) {
                methods.add(m);
            }
        }
        methods.sort(Comparator.comparing(Method::getName).thenComparing(m -> -m.getParameterCount()));
        int checked = 0;
        final List<String> accepted = new ArrayList<>();
        String last = "";
        final Handles closed = new Handles();
        closed.close();
        try (Handles h = new Handles()) {
            for (Method m : methods) {
                if (m.getName().equals(last)) {
                    continue; // the overload without the clock
                }
                last = m.getName();
                DatelogicException error = null;
                for (int level = 0; level < 3 && error == null; level++) {
                    for (long bad : BAD) {
                        final Handles use = level == 2 ? closed : h;
                        error = invoke(m, arguments(m, use, bad, level == 0, level == 1));
                        if (error != null) {
                            break;
                        }
                    }
                }
                for (int i = 0; i < EXTREME.length && error == null; i++) {
                    error = invoke(m, arguments(m, h, EXTREME[i], false, false));
                }
                if (error == null) {
                    accepted.add(m.getName());
                } else {
                    Support.check(!error.kind().isEmpty(), m.getName() + ": no kind");
                    checked++;
                }
            }
        }
        // A function with only numbers can accept each number; the library has no invalid input for it.
        System.out.println("ErrorsTest: " + checked + " functions rejected an input; accepted all inputs: " + accepted);
        Support.check(checked > 100, "checked: " + checked);
        for (String name : accepted) {
            for (Method m : Datelogic.class.getDeclaredMethods()) {
                if (m.getName().equals(name)) {
                    for (Class<?> t : m.getParameterTypes()) {
                        Support.check(t.isPrimitive(), name + " accepts every input but has a non-number argument");
                    }
                }
            }
        }
        shape();
        System.out.println("ErrorsTest: ok");
    }

    private static void shape() {
        DatelogicException e = Support.rejected(() -> Datelogic.calendarDaysInMonth(2040, 13), "month 13");
        Support.equal("error", e.kind(), "kind");
        Support.check(!e.reason().isEmpty(), "reason");
        e = Support.rejected(() -> Datelogic.calendarEpochSeconds(null), "null date");
        Support.equal("invalid-argument", e.kind(), "kind of null");
        Support.equal("value", e.argument(), "argument of null");
        final Settings s = Settings.of("en", true, Map.of(LocalDate.of(2040, 12, 25), "Christmas"),
                LocalTime.of(8, 0), LocalTime.of(16, 0));
        Support.equal("en", Datelogic.settingsContextGet(s, "language"), "language");
        s.close();
        e = Support.rejected(() -> Datelogic.settingsContextFirstWeekday(s), "closed handle");
        Support.equal("closed", e.kind(), "kind of closed");
        Support.equal("handle", e.argument(), "argument of closed");
        Support.equal(366L, Datelogic.calendarDaysInYear(2040), "the process goes on");
    }
}
