package Datelogic::Test;

use strict;
use warnings;
use Exporter 'import';
use File::Spec;
use FindBin;

our @EXPORT_OK = qw(repo_root slurp scenario_texts first_date);

sub repo_root { return File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, File::Spec->updir, File::Spec->updir ) ) }

sub slurp {
    my ($path) = @_;
    open my $in, '<:encoding(UTF-8)', $path or die "cannot read $path: $!";
    local $/ = undef;
    my $text = <$in>;
    close $in or die "cannot close $path: $!";
    return $text;
}

# One text for each plain scenario and one for each examples row (the rule of capi/tests/scenarios.rs).
sub scenario_texts {
    my ($text) = @_;
    my ( @out, $plain, $examples, $header );
    for my $line ( split /\n/, $text ) {
        ( my $t = $line ) =~ s/\A\s+|\s+\z//g;
        my $starts = $t =~ /\A(?:Scenario Outline|Scenario Template|Background|Feature)/;
        if ( $starts || $t =~ /\A(?:Scenario|Examples)/ ) {
            push @out, $plain if defined $plain;
            $plain    = ( $t =~ /\AScenario/ && !$starts ) ? q{} : undef;
            $examples = $t =~ /\AExamples/;
            $header   = 0;
        }
        elsif ( $examples && $t =~ /\A\|/ ) {
            push @out, $t if $header;
            $header = 1;
        }
        elsif ( defined $plain ) {
            $plain .= "$t\n";
        }
    }
    push @out, $plain if defined $plain;
    return @out;
}

# The first YYYY-MM-DD of the text with the clock HH:MM:SS after it, as six numbers.
sub first_date {
    my ($text) = @_;
    my @part = $text =~ /(?<!\d)(\d{4})-(\d\d)-(\d\d)(?: (\d\d):(\d\d):(\d\d))?/a or return;
    return [ map { $_ // 0 } @part ];
}

1;
