# The page r/README.md: each function of docs/language-surface.md and the example.
repo <- Sys.getenv("RMDL_REPO")
readme <- paste(readLines(file.path(repo, "r", "README.md"), encoding = "UTF-8", warn = FALSE), collapse = "\n")

test_that("each function of the surface is in r/ or named on the page with a reason", {
  rows <- grep("^\\| `", readLines(file.path(repo, "docs", "language-surface.md"), encoding = "UTF-8", warn = FALSE), value = TRUE)
  expect_gt(length(rows), 250L)
  for (row in rows) {
    cells <- trimws(strsplit(sub("^\\|", "", sub("\\|$", "", row)), "|", fixed = TRUE)[[1]])
    if (length(cells) >= 5L) {
      name <- sub("^rm_datelogic_", "", gsub("`", "", cells[[2]]))
      expect_true(exists(name, asNamespace("ricemathdatelogic"), inherits = FALSE), info = name)
      expect_true(grepl(paste0("`", name, "("), readme, fixed = TRUE), info = name)
    } else {
      path <- gsub("`", "", cells[[1]])
      expect_true(grepl(paste0("- `", path, "`: ", cells[[2]]), readme, fixed = TRUE), info = path)
      expect_false(grepl("not written yet|todo|later", tolower(cells[[2]])), info = path)
    }
  }
})

test_that("the example of the page has the output of the page", {
  block <- function(title) {
    m <- regmatches(readme, regexec(paste0("(?s)## ", title, "\n\n```[a-z]*\n(.*?)```"), readme, perl = TRUE))[[1]]
    expect_length(m, 2L)
    m[[2]]
  }
  script <- tempfile(fileext = ".R")
  writeLines(block("Example"), script)
  out <- system2(file.path(R.home("bin"), "Rscript"), c("--vanilla", script), stdout = TRUE, stderr = TRUE)
  expect_equal(paste0(paste(out, collapse = "\n"), "\n"), block("Output"))
})
