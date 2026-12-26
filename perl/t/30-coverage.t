use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib";
use Test2::V0;
use Math::RiceMath::Datelogic;
use Datelogic::Test qw(repo_root slurp);

# Given each function of docs/language-surface.md, when the coverage test runs, then perl/ has it,
# or its page names it with a reason ("not written yet" is not a reason).
my $root   = repo_root();
my $readme = slurp("$root/perl/README.md");
my $count  = 0;
for my $line ( split /\n/, slurp("$root/docs/language-surface.md") ) {
    next if $line !~ /\A\|/;
    my @cell = map { s/\A\s+|\s+\z//gr } split /\|/, substr $line, 1;
    next if !@cell || $cell[0] !~ /\A`/;
    ( my $path = $cell[0] ) =~ tr/`//d;
    if ( @cell >= 5 ) {
        ( my $name = $cell[1] ) =~ s/\A`rm_datelogic_|`\z//g;
        ok( Math::RiceMath::Datelogic->can($name), "function $name exists" );
        like( $readme, qr/`\Q$name\E\(/, "the page names $name" );
    }
    else {
        my $reason = $cell[1];
        ok( index( $readme, "- `$path`: $reason" ) >= 0, "the page gives the reason for $path" );
        unlike( lc $reason, qr/not written yet|todo|later/, "the reason of $path is a reason" );
    }
    $count++;
}
ok( $count > 100, "rows of the surface page: $count" );
done_testing;
