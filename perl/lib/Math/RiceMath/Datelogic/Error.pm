package Math::RiceMath::Datelogic::Error;

use strict;
use warnings;
use overload '""' => \&to_string, fallback => 1;

our $VERSION = '0.1.0';

sub new {
    my ( $class, %field ) = @_;
    return bless {
        kind     => $field{kind},
        argument => $field{argument},
        reason   => $field{reason} // q{},
    }, $class;
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);
}

sub kind     { return $_[0]{kind} }
sub argument { return $_[0]{argument} }
sub reason   { return $_[0]{reason} }

sub to_string {
    my ($self) = @_;
    my $text = 'datelogic error: ' . $self->{kind};
    $text .= ', argument ' . $self->{argument} if defined $self->{argument};
    $text .= ', reason ' . $self->{reason}     if length $self->{reason};
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::Datelogic::Error - the exception of the package

=head1 DESCRIPTION

A call that the library rejects dies with an object of this class. Use C<kind>, C<argument> and
C<reason>. C<argument> is C<undef> when the error does not name an argument.

=cut
