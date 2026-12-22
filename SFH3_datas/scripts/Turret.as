package
{
   import flash.display.MovieClip;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol3532")]
   public dynamic class Turret extends MovieClip
   {
      
      public var head:MovieClip;
      
      public var mc_hp:MovieClip;
      
      public var txt_level:TextField;
      
      public var txt_name:TextField;
      
      public function Turret()
      {
         super();
         addFrameScript(0,this.frame1,69,this.frame70);
      }
      
      internal function frame1() : *
      {
         stop();
      }
      
      internal function frame70() : *
      {
         gotoAndPlay("idle");
      }
   }
}

