# Covers the desktop for a while to test pausing. Usage: cover-window.py full|max SECONDS
import gi,sys
gi.require_version('Gtk','4.0')
from gi.repository import Gtk,GLib
mode,secs=sys.argv[1],int(sys.argv[2])
app=Gtk.Application()
def act(a):
    w=Gtk.ApplicationWindow(application=a,title='Occlusion test'); w.set_child(Gtk.Label(label=f'Emberwood pause test ({mode}), closes by itself'))
    (w.fullscreen if mode=='full' else w.maximize)(); w.present(); GLib.timeout_add_seconds(secs,a.quit)
app.connect('activate',act); app.run([])
