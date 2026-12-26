use strict;
use warnings;
use FindBin;
use lib "$FindBin::Bin/lib";
use File::Temp qw(tempfile);
use Test2::V0;
use Datelogic::Test qw(repo_root slurp);

# Given the example of the user page, when the gate runs it, then its output is the output on the page.
my $root   = repo_root();
my $readme = slurp("$root/perl/README.md");

sub block {
    my ($title) = @_;
    $readme =~ /## \Q$title\E\n\n```[a-z]*\n(.*?)```/s or die "no block $title";
    return $1;
}

my ($fh, $name) = tempfile(SUFFIX => '.pl', UNLINK => 1);
print {$fh} block('Example');
close $fh or die "cannot close $name: $!";
my $output = qx{"$^X" "-I$root/perl/lib" "$name" 2>&1};
is($? >> 8, 0,               'the example ran');
is($output, block('Output'), 'the output is the output of the page');
unlike($readme, qr/registry|CPAN|PAUSE/i, 'the page does not name a registry');
done_testing;
