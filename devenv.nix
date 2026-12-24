{
  pkgs,
  ...
}:

{
  packages = [ pkgs.gnumake pkgs.musl ];
  stdenv = pkgs.pkgsStatic.stdenv;

  languages.c.enable = true;
  languages.rust = {
    enable = true;
    channel = "nightly";
  };
}
