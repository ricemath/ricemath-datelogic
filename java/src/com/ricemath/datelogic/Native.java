package com.ricemath.datelogic;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.function.LongFunction;

/**
 * The base of the binding: loads the C library, converts values and turns a status into an exception.
 * It has no date logic.
 */
final class Native {
    private static final int DATETIME_SIZE = 40;
    private static final int DIFFERENCE_SIZE = 56;
    private static final String[] STATUS = {"ok", "null-pointer", "invalid-utf8", "buffer-too-small", "error", "panic"};
    private static final Map<String, Spec> SPECS = new HashMap<>();
    private static final Map<String, MethodHandle> LINKED = new ConcurrentHashMap<>();
    private static final String[] REASONS = Specs.REASONS.split(",");
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LOOKUP = load();

    /** One call of the table: the kind and the name of each argument, and the C argument names. */
    private record Spec(String[] kinds, String[] names, String[] raw) {}

    static {
        for (String line : Specs.TABLE.strip().split("\n")) {
            final String[] part = line.split("\\|", -1);
            final String[] items = part[1].isEmpty() ? new String[0] : part[1].split(";");
            final String[] kinds = new String[items.length];
            final String[] names = new String[items.length];
            for (int i = 0; i < items.length; i++) {
                final int cut = items[i].lastIndexOf(':');
                kinds[i] = items[i].substring(0, cut);
                names[i] = items[i].substring(cut + 1);
            }
            SPECS.put(part[0], new Spec(kinds, names, part[2].split(",")));
        }
    }

    private Native() {}

    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String path = System.getProperty("ricemath.datelogic.library");
        if (path == null) {
            path = System.getenv("RICEMATH_DATELOGIC_LIBRARY");
        }
        if (path != null) {
            return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
        }
        return SymbolLookup.libraryLookup(System.mapLibraryName("ricemath_datelogic_capi"), Arena.global());
    }

    /** Gives a list that {@link #call} made as a list of date-times. */
    @SuppressWarnings("unchecked")
    static List<DateTime> dateTimes(Object value) {
        return (List<DateTime>) value;
    }

    /** The clock of the system: UTC, whole seconds. */
    static DateTime clock() {
        return DateTime.of(ZonedDateTime.now(ZoneOffset.UTC).withNano(0));
    }

    private static DatelogicException fail(String kind, String argument, String reason) {
        return new DatelogicException(kind, argument, reason);
    }

    private static List<MemoryLayout> layouts(Spec s) {
        final List<MemoryLayout> out = new ArrayList<>();
        for (String kind : s.kinds) {
            if (kind.startsWith("num_in:")) {
                out.add(switch (kind.substring(7)) {
                    case "int64_t", "size_t" -> ValueLayout.JAVA_LONG;
                    case "double" -> ValueLayout.JAVA_DOUBLE;
                    default -> ValueLayout.JAVA_INT;
                });
            } else if (kind.equals("text_in") || kind.equals("ints_in")) {
                out.add(ValueLayout.ADDRESS);
                out.add(ValueLayout.JAVA_LONG);
            } else if (kind.equals("text_out") || kind.equals("dt_list_out")) {
                out.add(ValueLayout.ADDRESS);
                out.add(ValueLayout.JAVA_LONG);
                out.add(ValueLayout.ADDRESS);
            } else {
                out.add(ValueLayout.ADDRESS);
            }
        }
        out.add(ValueLayout.ADDRESS);
        return out;
    }

    @SuppressWarnings("restricted")
    private static MethodHandle link(String name, Spec s) {
        return LINKED.computeIfAbsent(name, n -> {
            final MemorySegment symbol = LOOKUP.find("rm_datelogic_" + n)
                    .orElseThrow(() -> fail("error", null, "missing-function-" + n));
            return LINKER.downcallHandle(symbol,
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts(s).toArray(new MemoryLayout[0])));
        });
    }

    private static long integer(Object value, String kind, String name) {
        final long number = ((Number) value).longValue();
        if (kind.endsWith("uint32_t") && (number < 0 || number > 0xFFFFFFFFL) || kind.endsWith("size_t") && number < 0) {
            throw fail("invalid-argument", name, "out-of-range");
        }
        return number;
    }

    private static MemorySegment datetime(Arena arena, DateTime v, String name) {
        if (v == null) {
            throw fail("invalid-argument", name, "null");
        }
        final MemorySegment m = arena.allocate(DATETIME_SIZE, 8);
        m.set(ValueLayout.JAVA_LONG, 0, v.year());
        final int[] f = {v.month(), v.day(), v.hour(), v.minute(), v.second(), v.offsetSeconds(), v.zoneIndex()};
        for (int i = 0; i < f.length; i++) {
            m.set(ValueLayout.JAVA_INT, 8 + 4L * i, f[i]);
        }
        return m;
    }

    private static DateTime readDatetime(MemorySegment m, long at) {
        final int[] f = new int[7];
        for (int i = 0; i < f.length; i++) {
            f[i] = m.get(ValueLayout.JAVA_INT, at + 8 + 4L * i);
        }
        return new DateTime(m.get(ValueLayout.JAVA_LONG, at), f[0], f[1], f[2], f[3], f[4], f[5], f[6]);
    }

    private static MemorySegment difference(Arena arena, Difference v, String name) {
        if (v == null) {
            throw fail("invalid-argument", name, "null");
        }
        final MemorySegment m = arena.allocate(DIFFERENCE_SIZE, 8);
        final long[] f = {v.years(), v.months(), v.weeks(), v.days(), v.hours(), v.minutes(), v.seconds()};
        for (int i = 0; i < f.length; i++) {
            m.set(ValueLayout.JAVA_LONG, 8L * i, f[i]);
        }
        return m;
    }

    private static Difference readDifference(MemorySegment m) {
        final long[] f = new long[7];
        for (int i = 0; i < f.length; i++) {
            f[i] = m.get(ValueLayout.JAVA_LONG, 8L * i);
        }
        return new Difference(f[0], f[1], f[2], f[3], f[4], f[5], f[6]);
    }

    private static Handle handle(String type, MemorySegment pointer) {
        return switch (type) {
            case "settings" -> new Settings(pointer);
            case "recurrence" -> new Recurrence(pointer);
            case "datevalue" -> new DateValue(pointer);
            default -> new BusinessCalendar(pointer);
        };
    }

    private static MemorySegment text(Arena arena, String value, String name) {
        if (value == null) {
            throw fail("invalid-argument", name, "null");
        }
        final byte[] bytes = value.getBytes(StandardCharsets.UTF_8);
        if (value.length() != new String(bytes, StandardCharsets.UTF_8).length()) {
            throw fail("invalid-utf8", name, "");
        }
        final MemorySegment m = arena.allocate(Math.max(bytes.length, 1));
        MemorySegment.copy(bytes, 0, m, ValueLayout.JAVA_BYTE, 0, bytes.length);
        return m;
    }

    /** Fills the C arguments of one call; each output adds a reader that gives its value after the call. */
    private static void arguments(Spec s, Object[] args, long capacity, Arena arena, MemorySegment needed,
            List<Object> c, List<LongFunction<Object>> readers) {
        int next = 0;
        for (int i = 0; i < s.kinds.length; i++) {
            final String kind = s.kinds[i];
            final String name = s.names[i];
            if (kind.startsWith("num_in:")) {
                final Object v = args[next++];
                final String type = kind.substring(7);
                c.add(switch (type) {
                    case "double" -> (Object) ((Number) v).doubleValue();
                    case "int32_t" -> (Object) ((Number) v).intValue();
                    case "uint32_t" -> (Object) (int) integer(v, kind, name);
                    default -> (Object) integer(v, kind, name);
                });
            } else if (kind.equals("text_in")) {
                final String value = (String) args[next++];
                c.add(text(arena, value, name));
                c.add((long) value.getBytes(StandardCharsets.UTF_8).length);
            } else if (kind.equals("ints_in")) {
                final long[] v = (long[]) args[next++];
                if (v == null) {
                    throw fail("invalid-argument", name, "null");
                }
                final MemorySegment m = arena.allocate(Math.max(8L * v.length, 8), 8);
                MemorySegment.copy(v, 0, m, ValueLayout.JAVA_LONG, 0, v.length);
                c.add(m);
                c.add((long) v.length);
            } else if (kind.equals("dt_in")) {
                c.add(datetime(arena, (DateTime) args[next++], name));
            } else if (kind.equals("diff_in")) {
                c.add(difference(arena, (Difference) args[next++], name));
            } else if (kind.equals("handle_in")) {
                final Handle h = (Handle) args[next++];
                if (h == null || h.segment() == null) {
                    throw fail("closed", name, "handle-is-closed");
                }
                c.add(h.segment());
            } else {
                output(kind, name, capacity, arena, needed, c, readers);
            }
        }
    }

    private static void output(String kind, String name, long capacity, Arena arena, MemorySegment needed,
            List<Object> c, List<LongFunction<Object>> readers) {
        if (kind.equals("text_out")) {
            final MemorySegment m = arena.allocate(Math.max(capacity, 1));
            c.addAll(List.of(m, capacity, needed));
            readers.add(n -> new String(m.asSlice(0, n).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8));
        } else if (kind.equals("dt_list_out")) {
            final MemorySegment m = arena.allocate(DATETIME_SIZE * Math.max(capacity, 1), 8);
            c.addAll(List.of(m, capacity, needed));
            readers.add(n -> {
                final List<DateTime> list = new ArrayList<>();
                for (long i = 0; i < n; i++) {
                    list.add(readDatetime(m, i * DATETIME_SIZE));
                }
                return list;
            });
        } else {
            final MemorySegment m = arena.allocate(DATETIME_SIZE * 2L, 8);
            c.add(m);
            readers.add(n -> switch (kind) {
                case "dt_out" -> readDatetime(m, 0);
                case "diff_out" -> readDifference(m);
                case "bool_out" -> m.get(ValueLayout.JAVA_INT, 0) != 0;
                case "u32x12_out" -> {
                    final long[] all = new long[12];
                    for (int i = 0; i < 12; i++) {
                        all[i] = Integer.toUnsignedLong(m.get(ValueLayout.JAVA_INT, 4L * i));
                    }
                    yield all;
                }
                case "num_out:int64_t", "num_out:size_t" -> m.get(ValueLayout.JAVA_LONG, 0);
                case "num_out:int32_t" -> m.get(ValueLayout.JAVA_INT, 0);
                case "handle_out" -> handle(name, m.get(ValueLayout.ADDRESS, 0));
                default -> throw fail("error", name, "unknown-kind");
            });
        }
    }

    /**
     * Calls the C function {@code rm_datelogic_<name>} with Java values.
     *
     * @param name the C name without the prefix
     * @param args the inputs, in the order of the C function
     * @return the outputs, in the order of the C function
     */
    static Object[] call(String name, Object... args) {
        final Spec s = SPECS.get(name);
        final MethodHandle target = link(name, s);
        long capacity = 256;
        for (int pass = 0; ; pass++) {
            try (Arena arena = Arena.ofConfined()) {
                final MemorySegment needed = arena.allocate(8, 8);
                final MemorySegment detail = arena.allocate(12, 4);
                final List<Object> c = new ArrayList<>();
                final List<LongFunction<Object>> readers = new ArrayList<>();
                arguments(s, args, capacity, arena, needed, c, readers);
                c.add(detail);
                final int status = (int) target.invokeWithArguments(c);
                final long count = needed.get(ValueLayout.JAVA_LONG, 0);
                if (status == 3 && count > capacity && pass == 0) {
                    capacity = count;
                    continue;
                }
                if (status != 0) {
                    throw error(s, status, detail.get(ValueLayout.JAVA_INT, 4), detail.get(ValueLayout.JAVA_INT, 8));
                }
                final Object[] outs = new Object[readers.size()];
                for (int i = 0; i < outs.length; i++) {
                    outs[i] = readers.get(i).apply(count);
                }
                return outs;
            } catch (RuntimeException | Error e) {
                throw e;
            } catch (Throwable e) {
                throw new IllegalStateException(e);
            }
        }
    }

    private static DatelogicException error(Spec s, int status, int argument, int reason) {
        final String raw = argument >= 0 && argument < s.raw.length ? s.raw[argument].replaceFirst("_length$", "") : null;
        String why = "";
        if (status == 4) {
            why = reason == -1 ? "pattern-invalid-regex" : reason == -2 ? "pattern-no-match"
                    : reason >= 0 && reason < REASONS.length ? REASONS[reason] : String.valueOf(reason);
        }
        return fail(status < STATUS.length ? STATUS[status] : "status-" + status, raw, why);
    }
}
