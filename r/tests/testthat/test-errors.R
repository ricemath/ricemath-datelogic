# One invalid input for each function: the caller gets the kind and the argument name; the process goes on.
test_that("each function with inputs rejects a missing value with kind and argument", {
  ns <- asNamespace("ricemathdatelogic")
  names <- setdiff(getNamespaceExports("ricemathdatelogic"), c("settings", "datetime", "difference"))
  checked <- 0L
  for (name in names) {
    f <- get(name, ns)
    args <- names(formals(f))
    if (length(args) == 0L) next
    call_args <- stats::setNames(rep(list(NA), length(args)), args)
    error <- tryCatch({ do.call(f, call_args); NULL }, ricemath_datelogic_error = function(e) e)
    expect_false(is.null(error), info = name)
    expect_true(nzchar(error$kind), info = name)
    expect_true(is.character(error$argument) && nzchar(error$argument), info = name)
    checked <- checked + 1L
  }
  expect_gt(checked, 100L)
  expect_equal(calendar_days_in_year(2040), 366)  # the process goes on
})

test_that("an error has kind, argument and reason", {
  e <- tryCatch(calendar_days_in_month(2040, 13), ricemath_datelogic_error = function(e) e)
  expect_equal(e$kind, "error")
  expect_null(e$argument)
  expect_true(nzchar(e$reason))
  e <- tryCatch(calendar_days_in_month(2^70, 1), ricemath_datelogic_error = function(e) e)
  expect_equal(c(e$kind, e$argument, e$reason), c("invalid-argument", "year", "out-of-range"))
  expect_s3_class(e, "error")
})

test_that("a closed handle is an error and a second close does nothing", {
  s <- settings(language = "en")
  settings_context_free(s)
  settings_context_free(s)
  e <- tryCatch(settings_context_first_weekday(s), ricemath_datelogic_error = function(e) e)
  expect_equal(c(e$kind, e$argument), c("closed", "handle"))
})
