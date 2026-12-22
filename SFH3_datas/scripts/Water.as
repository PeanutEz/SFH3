package
{
   import flash.display.MovieClip;
   import flash.display.Shape;
   
   public class Water extends Shape
   {
      
      private var game:Game;
      
      private var dots:Array;
      
      private var waterSet:Boolean;
      
      private var MC:MovieClip;
      
      private var fc:uint;
      
      public function Water(_game:Game)
      {
         super();
         this.game = _game;
         this.fc = 0;
         blendMode = "hardlight";
      }
      
      public function setWater(_MC:MovieClip) : void
      {
         var ob:Object = null;
         this.MC = _MC;
         this.MC.visible = false;
         this.dots = [];
         for(var i:uint = 0; i < this.MC.width / 20; i++)
         {
            ob = {};
            ob.x = i * 20 + this.MC.x;
            ob.y = ob.oy = ob.toY = this.MC.y;
            ob.yVel = 0;
            ob.yAcc = 0;
            ob.mass = 10;
            this.dots.push(ob);
         }
         this.waterSet = true;
      }
      
      public function disableWater(_MC:MovieClip) : void
      {
         this.MC = _MC;
         this.MC.visible = false;
         this.dots = [];
         this.waterSet = false;
      }
      
      public function inWater(_x:Number, _y:Number) : Boolean
      {
         if(!this.waterSet)
         {
            return false;
         }
         return UT.inBox(_x,_y,this.MC.x,this.MC.y,this.MC.width,this.MC.height);
      }
      
      public function startWave(_dotNum:int, _pow:Number) : void
      {
         if(!this.waterSet)
         {
            return;
         }
         if(_dotNum < 0 || _dotNum >= this.dots.length)
         {
            return;
         }
         this.dots[_dotNum].yVel = _pow;
      }
      
      public function startWaveAtPos(_pos:Number, _pow:Number) : void
      {
         if(!this.waterSet)
         {
            return;
         }
         var dotNum:int = Math.round((_pos - this.MC.x) / 20);
         if(dotNum < 0 || dotNum >= this.dots.length)
         {
            return;
         }
         this.dots[dotNum].yVel = _pow;
      }
      
      public function EnterFrame() : void
      {
         var i:uint = 0;
         var dotNum:uint = 0;
         var fExtensionY:Number = NaN;
         var fForceY:Number = NaN;
         var fBounceResist:Number = NaN;
         var fFriction:Number = NaN;
         var fF:Number = NaN;
         if(!this.waterSet)
         {
            return;
         }
         ++this.fc;
         for(i = 0; i < this.game.units.length; i++)
         {
            if(!this.game.units[i].dead)
            {
               if(this.inWater(this.game.units[i].x,this.game.units[i].y))
               {
                  dotNum = Math.round((this.game.units[i].x - this.MC.x) / 20);
                  if(Boolean(this.game.units[i].mov.jumping) && this.game.units[i].mov.yVel > 0)
                  {
                     this.startWave(dotNum,4);
                  }
                  else if(Boolean(this.game.units[i].mov.jumping) && this.game.units[i].mov.yVel < 0)
                  {
                     this.startWave(dotNum,-5);
                  }
                  else if(this.game.units[i].mov.xVel < 0)
                  {
                     this.startWave(dotNum - 1,2);
                     this.startWave(dotNum - 3,-2);
                     this.startWave(dotNum + 1,-1);
                  }
                  else if(this.game.units[i].mov.xVel > 0)
                  {
                     this.startWave(dotNum + 1,2);
                     this.startWave(dotNum + 3,-2);
                     this.startWave(dotNum - 1,-1);
                  }
                  else if(this.game.units[i].mov.crouching)
                  {
                     this.startWave(dotNum,0.5);
                  }
               }
            }
         }
         for(i = 0; i < this.dots.length; i++)
         {
            fExtensionY = 0;
            fForceY = 0;
            fBounceResist = 5;
            fFriction = 1.05;
            fF = 0.7;
            if(i > 0)
            {
               fExtensionY = this.dots[i - 1].y - this.dots[i].y;
               fForceY += fExtensionY * -fF;
            }
            if(i < this.dots.length - 1)
            {
               fExtensionY = this.dots[i].y - this.dots[i + 1].y;
               fForceY += fExtensionY * fF;
            }
            fExtensionY = this.dots[i].y - this.dots[i].oy;
            fForceY += fF / fBounceResist * fExtensionY;
            this.dots[i].yAcc = -fForceY / this.dots[i].mass;
            this.dots[i].yVel += this.dots[i].yAcc;
            this.dots[i].toY += this.dots[i].yVel;
            this.dots[i].yVel /= fFriction;
         }
         for(i = 0; i < this.dots.length; i++)
         {
            this.dots[i].y = this.dots[i].toY;
         }
         graphics.clear();
         graphics.lineStyle(2,MatchSettings.useMap.water,1);
         graphics.beginFill(MatchSettings.useMap.water,0.8);
         graphics.moveTo(this.dots[0].x,this.dots[0].y);
         for(i = 1; i < this.dots.length; i++)
         {
            if(i == 1)
            {
               graphics.lineTo((this.dots[i - 1].x + this.dots[i].x) / 2,(this.dots[i - 1].y + this.dots[i].y) / 2);
            }
            else if(i < this.dots.length - 1)
            {
               graphics.curveTo(this.dots[i - 1].x,this.dots[i - 1].y,(this.dots[i - 1].x + this.dots[i].x) / 2,(this.dots[i - 1].y + this.dots[i].y) / 2);
            }
         }
         graphics.lineTo(this.dots[this.dots.length - 1].x,this.dots[this.dots.length - 1].y);
         graphics.lineTo(this.MC.x + this.MC.width,this.MC.y + this.MC.height);
         graphics.lineTo(this.MC.x,this.MC.y + this.MC.height);
         graphics.lineTo(this.dots[0].x,this.dots[0].y);
         graphics.endFill();
      }
   }
}

