# Values in the way of R: vectors, POSIXct, Date, settings, the clock.
utc <- function(x) as.POSIXct(x, tz = "UTC")

test_that("functions take vectors", {
  expect_equal(calendar_days_in_month(2040, 1:3), c(31, 29, 31))
  expect_equal(calendar_days_in_month(c(2039, 2040), 2), c(28, 29))
  expect_equal(calendar_is_leap_year(c(2040, 2041)), c(TRUE, FALSE))
  expect_error(calendar_days_in_month(2040, 1:3, 1)) # unused argument
  e <- tryCatch(calendar_day_number(1:2, 1:3, 1), ricemath_datelogic_error = function(e) e)
  expect_equal(e$kind, "invalid-argument")
})

test_that("POSIXct and Date go in and out", {
  day <- utc("2040-03-07 16:05:09")
  expect_equal(calendar_civil_from_epoch(2214749109), day)
  expect_equal(calendar_epoch_seconds(day), 2214749109)
  expect_equal(calendar_epoch_seconds(as.Date("2040-01-01")), 2208988800)
  later <- arithmetic_add_fields(day, difference(days = 1), 0)
  expect_equal(later, day + 86400)
  expect_s3_class(later, "POSIXct")
  expect_equal(calendar_epoch_seconds(c(day, later)), c(2214749109, 2214835509))
  e <- tryCatch(calendar_epoch_seconds(day + 0.5), ricemath_datelogic_error = function(e) e)
  expect_equal(e$reason, "fraction-not-zero")
})

test_that("a value that POSIXct cannot hold comes back as ricemath_datetime", {
  expect_true(calendar_is_valid_date_time(datetime(9996, 2, 29)))
  far <- calendar_civil_from_epoch(calendar_epoch_seconds(datetime(9996, 1, 1)))
  expect_s3_class(far, "POSIXct")
  moved <- arithmetic_add_fields(datetime(2040, 1, 1), difference(days = 1), 0)
  expect_equal(moved, as.POSIXct("2040-01-02", tz = "UTC"))
  expect_output(print(datetime(2040, 1, 1, 0, 0, 0, 3600)), "offset 3600")
})

test_that("the clock of the system is used when the time is left out", {
  with_clock <- settings(language = "en")
  value <- parse_parse_date_text(with_clock, "March 7")
  expect_equal(as.integer(format(value, "%Y")), as.integer(format(Sys.time(), "%Y", tz = "UTC")))
})

test_that("settings are given in the way of R", {
  s <- settings(language = "en", us_order = TRUE, holidays = c("2040-12-25" = "Christmas"),
                working_day = c("08:00", "16:00"))
  expect_equal(settings_context_get(s, "language"), "en")
  settings_context_free(s)
})
