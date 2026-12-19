#!/usr/bin/env sh
# surface-dtx detachment handler

# do not detach while the discrete GPU in the base is in use (remove to disable)
check_dgpu=/usr/lib/surface-dtx/check-dgpu
if [ -x "$check_dgpu" ]; then
    "$check_dgpu" || exit $EXIT_DETACH_ABORT
fi

# unmount all USB devices
for usb_dev in /dev/disk/by-id/usb-*
do
    dev=$(readlink -f $usb_dev)
    mount -l | grep -q "^$dev\s" && umount "$dev"
done

# signal commence
exit $EXIT_DETACH_COMMENCE
# The exit signal determines the continuation of the detachment-procedure. A
# value of EXIT_DETACH_COMMENCE (0/success), causes the detachment procedure
# to open the latch, while a value of EXIT_DETACH_ABORT (1, or any other
# non-zero value) will cause the detachment-procedure to be aborted. On an
# abort caused by this script, the detach_abort handler will _not_ be
# executed. It is therefore the the responsibility of this handler-executable
# to ensure the device state is properly reset to the state before its
# execution, if required.
#
# When aborting, the handler can tell the user why by writing the following
# lines to its standard output, which are then shown by surface-dtx-userd:
#
#   abort-reason=<code>     Code consisting of lower-case letters, digits, and
#                           dashes.
#   abort-detail=<text>     Additional information, shown as-is. Can be given
#                           multiple times.
