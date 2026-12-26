# The base of the binding: recycling over vectors, the clock, settings and the error condition.
# The binding has no date logic: every result is the result of the C library.

.rm_condition <- function(res) {
  reason <- res$reason
  if (is.numeric(reason)) {
    reason <- if (reason == -1) "pattern-invalid-regex" else if (reason == -2) "pattern-no-match" else
      if (reason >= 0 && reason < length(.rm_reasons)) .rm_reasons[[reason + 1L]] else as.character(reason)
  }
  argument <- if (is.na(res$argument)) NULL else res$argument
  msg <- paste0(res$kind, ": argument ", if (is.null(argument)) "none" else argument, ": ", reason)
  structure(class = c("ricemath_datelogic_error", "error", "condition"),
            list(message = msg, call = NULL, kind = res$kind, argument = argument, reason = reason))
}

.rm_check <- function(res) {
  if (inherits(res, "rm_status")) stop(.rm_condition(res))
  res
}

# The given time, or the clock of the system (UTC, whole seconds) when the caller leaves it out.
.rm_clock <- function(x) {
  if (is.null(x)) .POSIXct(floor(as.numeric(Sys.time())), tz = "UTC") else x
}

.rm_scalar <- function(x) is.list(x) || is.environment(x) || typeof(x) == "externalptr"

.rm_vec <- function(fn, args, fixed) {
  lens <- vapply(seq_along(args), function(i) if (fixed[[i]] || .rm_scalar(args[[i]])) 1L else length(args[[i]]), 1L)
  n <- if (length(lens)) max(lens) else 1L
  if (any(lens == 0L)) return(NULL)
  one <- function(i) {
    a <- lapply(seq_along(args), function(k) if (lens[[k]] == 1L) args[[k]] else args[[k]][[i]])
    # `[[` drops the class of a POSIXct or Date: take them back
    a <- lapply(seq_along(args), function(k) {
      if (lens[[k]] == 1L && !(n > 1L && FALSE)) args[[k]] else args[[k]][i]
    })
    .rm_check(do.call(.Call, c(list(fn), a)))
  }
  res <- lapply(seq_len(n), one)
  if (n == 1L) return(res[[1L]])
  .rm_simplify(res)
}

.rm_simplify <- function(res) {
  if (all(vapply(res, inherits, NA, "POSIXct"))) {
    return(.POSIXct(vapply(res, as.numeric, 1), tz = "UTC"))
  }
  if (all(vapply(res, function(x) is.atomic(x) && length(x) == 1L && is.null(attributes(x)), NA))) return(unlist(res))
  res
}

#' A date-time that POSIXct cannot hold (year 0, an offset, second 60), or for exact fields.
datetime <- function(year, month = 1L, day = 1L, hour = 0L, minute = 0L, second = 0L,
                     offset_seconds = 0L, zone_index = 0L) {
  structure(list(year = year, month = month, day = day, hour = hour, minute = minute, second = second,
                 offset_seconds = offset_seconds, zone_index = zone_index), class = "ricemath_datetime")
}

difference <- function(years = 0L, months = 0L, weeks = 0L, days = 0L, hours = 0L, minutes = 0L, seconds = 0L) {
  structure(list(years = years, months = months, weeks = weeks, days = days, hours = hours,
                 minutes = minutes, seconds = seconds), class = "ricemath_difference")
}

print.ricemath_datetime <- function(x, ...) {
  cat(sprintf("%04d-%02d-%02d %02d:%02d:%02d offset %d zone %d\n", x$year, x$month, x$day, x$hour,
              x$minute, x$second, x$offset_seconds, x$zone_index))
  invisible(x)
}

print.ricemath_difference <- function(x, ...) {
  cat("difference:", paste(names(x), unlist(x), sep = "=", collapse = " "), "\n")
  invisible(x)
}

.rm_seconds <- function(v, name) {
  if (is.numeric(v)) return(v)
  p <- as.numeric(strsplit(v, ":", fixed = TRUE)[[1]])
  if (anyNA(p) || length(p) < 2L || length(p) > 3L) stop(.rm_condition(structure(
    list(kind = "invalid-argument", argument = name, reason = "not-a-time"), class = "rm_status")))
  p[[1]] * 3600 + p[[2]] * 60 + if (length(p) == 3L) p[[3]] else 0
}

# Settings in the way of R: language "en", us_order TRUE or FALSE, holidays as a named character
# vector (names are dates "YYYY-MM-DD", values are the names), working_day as c("08:00", "16:00").
settings <- function(language = NULL, us_order = NULL, holidays = NULL, working_day = NULL) {
  h <- settings_context_new()
  if (!is.null(language)) settings_set_language(h, language)
  if (!is.null(us_order)) settings_set_date_order(h, as.integer(us_order))
  for (i in seq_along(holidays)) settings_context_add_holiday(h, names(holidays)[[i]], holidays[[i]])
  if (!is.null(working_day)) {
    s <- vapply(working_day, .rm_seconds, 1, name = "working_day")
    settings_set_working_day(h, s[[1]], s[[2]])
  }
  h
}
