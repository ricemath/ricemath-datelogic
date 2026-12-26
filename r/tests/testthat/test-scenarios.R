# Replay of the scenarios of spec/features/ (read in place) against the result of the Rust adapter.
repo <- Sys.getenv("RMDL_REPO")
adapter <- file.path(repo, "target", "debug", "datelogic-adapter")
MINIMUM <- 300L
PER_FILE <- 12L

# One text for each plain scenario and one for each examples row (the rule of capi/tests/scenarios.rs).
scenario_texts <- function(lines) {
  out <- character(); plain <- NULL; examples <- FALSE; header <- FALSE
  flush <- function() if (!is.null(plain)) out <<- c(out, plain)
  for (line in trimws(lines)) {
    starts <- grepl("^(Scenario Outline|Scenario Template|Background|Feature)", line)
    if (starts || grepl("^(Scenario|Examples)", line)) {
      flush()
      is_plain <- grepl("^Scenario", line) && !starts
      plain <- if (is_plain) "" else NULL
      examples <- grepl("^Examples", line); header <- FALSE
    } else if (examples && startsWith(line, "|")) {
      if (header) out <- c(out, line)
      header <- TRUE
    } else if (!is.null(plain)) {
      plain <- paste0(plain, line, "\n")
    }
  }
  flush()
  out
}

first_date <- function(text) {
  m <- regmatches(text, regexec("(?<!\\d)(\\d{4})-(\\d\\d)-(\\d\\d)(?: (\\d\\d):(\\d\\d):(\\d\\d))?", text, perl = TRUE))[[1]]
  if (length(m) == 0L) return(NULL)
  v <- suppressWarnings(as.numeric(m[-1])); v[is.na(v)] <- 0
  v
}

r_results <- function(f) {
  wide <- datetime(f[[1]], f[[2]], f[[3]], f[[4]], f[[5]], f[[6]])
  calls <- list(
    function() as.integer(calendar_is_leap_year(f[[1]])),
    function() calendar_days_in_month(f[[1]], f[[2]]),
    function() calendar_weekday(f[[1]], f[[2]], f[[3]]),
    function() calendar_day_number(f[[1]], f[[2]], f[[3]]),
    function() calendar_epoch_seconds(wide),
    function() as.integer(calendar_is_valid_date_time(wide)))
  lapply(calls, function(call) tryCatch(list(completed = TRUE, value = call()),
                                         ricemath_datelogic_error = function(e) list(completed = FALSE)))
}

adapter_requests <- function(f) {
  items <- list(list("leap-year", list(f[[1]])), list("days-in-month", list(f[[1]], f[[2]])),
                list("weekday", list(list(f[[1]], f[[2]], f[[3]]))),
                list("day-number", list(list(f[[1]], f[[2]], f[[3]]))),
                list("epoch-seconds", list(as.list(f[1:6]))), list("validate-date", list(as.list(f[1:6]))))
  lapply(items, function(i) list(op = "calendar.call", `function` = i[[1]], profile = "calendar", args = i[[2]]))
}

test_that("scenarios of all families have the result of Rust", {
  expect_true(file.exists(adapter))
  dates <- list(); families <- character()
  for (path in sort(list.files(file.path(repo, "spec", "features"), "\\.feature$", recursive = TRUE, full.names = TRUE))) {
    found <- Filter(Negate(is.null), lapply(scenario_texts(readLines(path, encoding = "UTF-8", warn = FALSE)), first_date))
    dates <- c(dates, head(found, PER_FILE))
    if (length(found)) families <- union(families, basename(dirname(path)))
  }
  expect_gte(length(dates), MINIMUM)
  expect_gte(length(families), 3L)
  reqs <- unlist(lapply(dates, adapter_requests), recursive = FALSE)
  body <- jsonlite::toJSON(list(family = "calendar", requests = reqs), auto_unbox = TRUE, digits = NA)
  out <- system2(adapter, input = as.character(body), stdout = TRUE, stderr = FALSE,
                 env = c("TZ=Etc/UTC", "LANG=C.UTF-8", "LC_ALL=C.UTF-8"))
  theirs <- jsonlite::fromJSON(paste(out, collapse = "\n"), simplifyVector = FALSE)$results
  expect_length(theirs, 6L * length(dates))
  for (i in seq_along(dates)) {
    mine <- r_results(dates[[i]]); ref <- theirs[(6L * (i - 1L) + 1L):(6L * i)]
    for (k in 1:6) {
      expect_equal(mine[[k]]$completed, ref[[k]]$completed, info = paste(dates[[i]], collapse = " "))
      if (mine[[k]]$completed) expect_equal(as.numeric(mine[[k]]$value), as.numeric(ref[[k]]$value))
    }
  }
})
