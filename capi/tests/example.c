/* The complete example of docs/c-api.md. The gate compiles, runs and compares it. */
#include <stdio.h>
#include <string.h>

#include "ricemath_datelogic.h"

int main(void) {
    rm_datelogic_detail detail;
    int64_t number = 0;
    int64_t weekday = 0;
    int64_t epoch = 0;
    rm_datelogic_datetime value;
    uint8_t text[64];
    size_t needed = 0;
    int32_t status;

    /* A plain function: the day number and the weekday of 2040-02-29. */
    status = rm_datelogic_calendar_day_number(2040, 2, 29, &number, &detail);
    printf("day_number status=%d value=%lld\n", (int)status, (long long)number);
    status = rm_datelogic_calendar_weekday(2040, 2, 29, &weekday, &detail);
    printf("weekday status=%d value=%lld\n", (int)status, (long long)weekday);

    /* A date-time value: seconds since 1970 in, a plain struct, text out. */
    epoch = 2214749109LL;
    status = rm_datelogic_calendar_civil_from_epoch(epoch, &value, &detail);
    printf("civil status=%d %04lld-%02d-%02d %02d:%02d:%02d\n", (int)status, (long long)value.year,
           (int)value.month, (int)value.day, (int)value.hour, (int)value.minute, (int)value.second);
    status = rm_datelogic_instant_format_shown_utc(&value, text, sizeof text, &needed, &detail);
    printf("format status=%d needed=%zu text=%.*s\n", (int)status, needed, (int)needed, (const char *)text);

    /* Text in: the bytes and the length, no zero byte. */
    status = rm_datelogic_edge_calendar_weekday_number((const uint8_t *)"Friday", 6, &number, &detail);
    printf("weekday_number status=%d value=%lld\n", (int)status, (long long)number);

    /* A null pointer gives a status and the number of the argument. */
    status = rm_datelogic_calendar_day_number(2040, 2, 29, NULL, &detail);
    printf("null status=%d kind=%d argument=%d\n", (int)status, (int)detail.kind, (int)detail.argument);

    /* Bad UTF-8 gives its own status. */
    status = rm_datelogic_edge_calendar_weekday_number((const uint8_t *)"\xff\xfe", 2, &number, &detail);
    printf("bad_utf8 status=%d kind=%d argument=%d\n", (int)status, (int)detail.kind, (int)detail.argument);

    /* A short buffer gives its own status, the necessary length, and no write past the end. */
    {
        uint8_t small[8];
        memset(small, 'x', sizeof small);
        needed = 0;
        status = rm_datelogic_edge_calendar_weekday_name(5, small, 3, &needed, &detail);
        printf("short status=%d needed=%zu guard=%c%c%c%c%c\n", (int)status, needed, small[3], small[4],
               small[5], small[6], small[7]);
    }

    /* An opaque handle: new, use, free. */
    {
        rm_datelogic_settings *settings = NULL;
        status = rm_datelogic_settings_context_new(&settings, &detail);
        printf("settings_new status=%d handle=%s\n", (int)status, settings != NULL ? "yes" : "no");
        status = rm_datelogic_settings_context_free(settings, &detail);
        printf("settings_free status=%d\n", (int)status);
    }
    return 0;
}
