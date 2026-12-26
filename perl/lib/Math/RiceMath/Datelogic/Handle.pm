package Math::RiceMath::Datelogic::Handle;

use strict;
use warnings;

our $VERSION = '0.1.0';
my %FREE = (
    settings          => 'settings_context_free',
    recurrence        => 'recurrence_recurrence_free',
    datevalue         => 'date_set_datevalue_free',
    business_calendar => 'business_calendar_free',
);

sub from_pointer {
    my ( $class, $kind, $pointer ) = @_;
    return bless { kind => $kind, pointer => $pointer }, $class;
}

sub kind    { return $_[0]{kind} }
sub pointer { return $_[0]{pointer} }

sub close {    ## no critic (ProhibitBuiltinHomonyms)
    my ($self) = @_;
    return if !defined $self->{pointer};
    Math::RiceMath::Datelogic::_call( $FREE{ $self->{kind} }, [$self], 1 );
    $self->{pointer} = undef;
    return;
}

sub DESTROY {
    my ($self) = @_;
    local ( $@, $! );
    eval { $self->close; 1 };
    return;
}

1;

__END__

=head1 NAME

Math::RiceMath::Datelogic::Handle - a handle of the C library

=head1 DESCRIPTION

C<close> frees the handle. The end of the life of the object frees it too. A second call of
C<close> does nothing.

=cut
