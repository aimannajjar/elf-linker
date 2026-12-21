{
  pkgs,
  ...
}:

{
  packages = [ pkgs.gnumake ];

  languages.c.enable = true;
  languages.rust = {
    enable = true;
    channel = "nightly";
  };
}


